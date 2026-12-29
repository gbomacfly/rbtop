//! Runs the real binary in a pseudo terminal, presses keys and reads the screen.
//!
//! Safety: every rbtop started here gets RBTOP_TEST_SIGNALS, so it can only
//! signal the process group that the test created for it (see procs.rs).

use std::fs::{self, File};
use std::io::{Read, Write};
use std::os::unix::io::{AsRawFd, FromRawFd};
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::path::PathBuf;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

/// Generous, because CI runners are slow at times. Only a failing test waits this long.
const PATIENCE: Duration = Duration::from_secs(20);

// ------------------------------------------------------------- terminal

/// Understands exactly what rbtop sends and panics on everything else, so
/// broken output and control characters from process names fail the tests.
struct Term {
    w: usize,
    h: usize,
    grid: Vec<Vec<char>>,
    /// The screen after the last complete frame.
    shown: Vec<String>,
    frames: u32,
    x: usize,
    y: usize,
    pending: Vec<u8>,
    modes: Vec<(u32, bool)>,
    /// What came while the full-screen mode was off.
    outside: String,
    /// Between a resize and the next full redraw frames may have the old size.
    resizing: bool,
}

impl Term {
    fn new(w: usize, h: usize) -> Term {
        Term { w, h, grid: vec![vec![' '; w]; h], shown: Vec::new(), frames: 0, x: 0, y: 0, pending: Vec::new(), modes: Vec::new(), outside: String::new(), resizing: false }
    }

    fn resize(&mut self, w: usize, h: usize) {
        (self.w, self.h) = (w, h);
        self.grid = vec![vec![' '; w]; h];
        self.resizing = true;
    }

    fn mode(&self, n: u32) -> bool {
        self.modes.iter().rev().find(|m| m.0 == n).is_some_and(|m| m.1)
    }

    fn feed(&mut self, data: &[u8]) {
        self.pending.extend_from_slice(data);
        let buf = std::mem::take(&mut self.pending);
        let mut i = 0;
        while i < buf.len() {
            if buf[i] == 0x1b {
                // ESC [ parameters final
                let Some(end) = buf[i..].iter().skip(2).position(|b| (0x40..=0x7e).contains(b)).map(|p| i + 2 + p) else { break };
                assert_eq!(buf[i + 1], b'[', "unexpected escape sequence");
                let par = std::str::from_utf8(&buf[i + 2..end]).unwrap();
                self.csi(par, buf[end]);
                i = end + 1;
                continue;
            }
            let len = match buf[i] {
                0..=0x7f => 1,
                0xc0..=0xdf => 2,
                0xe0..=0xef => 3,
                _ => 4,
            };
            if i + len > buf.len() {
                break;
            }
            let c = std::str::from_utf8(&buf[i..i + len]).expect("valid UTF-8").chars().next().unwrap();
            self.put(c);
            i += len;
        }
        self.pending = buf[i..].to_vec();
    }

    fn put(&mut self, c: char) {
        if !self.mode(1049) {
            self.outside.push(c); // not drawn by rbtop's screen: an error message
            return;
        }
        assert!(!c.is_control(), "control character {:#x} on the screen", c as u32);
        if self.x < self.w && self.y < self.h {
            self.grid[self.y][self.x] = c;
        } else {
            assert!(self.resizing, "{c:?} written outside the screen at {},{}", self.x, self.y);
        }
        self.x += 1;
    }

    fn csi(&mut self, par: &str, fin: u8) {
        match fin {
            b'H' => {
                let (y, x) = par.split_once(';').expect("row;column");
                (self.y, self.x) = (y.parse::<usize>().unwrap() - 1, x.parse::<usize>().unwrap() - 1);
            }
            b'J' => {
                assert_eq!(par, "2");
                self.grid = vec![vec![' '; self.w]; self.h];
                (self.x, self.y) = (0, 0);
            }
            b'm' => assert!(par.bytes().all(|b| b.is_ascii_digit() || b == b';'), "colour {par:?}"),
            b'h' | b'l' => {
                let n = par.strip_prefix('?').expect("private mode").parse().unwrap();
                self.modes.push((n, fin == b'h'));
                if n == 2026 && fin == b'l' {
                    self.frames += 1;
                    self.shown = self.grid.iter().map(|r| r.iter().collect()).collect();
                }
            }
            _ => panic!("unexpected sequence ESC [ {par} {}", fin as char),
        }
    }
}

// ----------------------------------------------------------------- rbtop

struct Ui {
    child: Child,
    pty: File,
    term: Term,
    home: PathBuf,
}

static NEXT: AtomicU32 = AtomicU32::new(0);

fn winsize(w: usize, h: usize) -> libc::winsize {
    libc::winsize { ws_row: h as u16, ws_col: w as u16, ws_xpixel: 0, ws_ypixel: 0 }
}

impl Ui {
    /// `group`: the only process group that this rbtop may signal.
    fn start(w: usize, h: usize, cfg: &str, env: &[(&str, &str)], group: Option<u32>) -> Ui {
        let home = std::env::temp_dir().join(format!("rbtop-ui-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        fs::create_dir_all(home.join(".config/rbtop")).unwrap();
        fs::write(home.join(".config/rbtop/rbtop.cfg"), format!("update_ms=\"500\"\nshow_gpu=\"false\"\n{cfg}")).unwrap();
        let (mut master, mut slave) = (0, 0);
        let mut ws = winsize(w, h);
        // openpty takes *mut or *const winsize depending on the platform
        let r = unsafe { libc::openpty(&mut master, &mut slave, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::addr_of_mut!(ws).cast()) };
        assert_eq!(r, 0, "openpty: {}", std::io::Error::last_os_error());
        let (pty, slave) = unsafe { (File::from_raw_fd(master), File::from_raw_fd(slave)) };
        unsafe {
            libc::fcntl(master, libc::F_SETFD, libc::FD_CLOEXEC);
            libc::fcntl(master, libc::F_SETFL, libc::O_NONBLOCK);
        }
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_rbtop"));
        cmd.env_clear()
            .env("HOME", &home)
            .env("PATH", "/usr/bin:/bin")
            .env("TERM", "xterm-256color")
            .env("RBTOP_TEST_SIGNALS", group.map_or("none".into(), |g| g.to_string()))
            .envs(env.iter().copied())
            .stdin(Stdio::from(slave.try_clone().unwrap()))
            .stdout(Stdio::from(slave.try_clone().unwrap()))
            .stderr(Stdio::from(slave));
        unsafe {
            cmd.pre_exec(|| {
                if libc::setsid() < 0 || libc::ioctl(0, libc::TIOCSCTTY as _, 0) < 0 {
                    return Err(std::io::Error::last_os_error());
                }
                Ok(())
            });
        }
        let child = cmd.spawn().unwrap();
        let mut ui = Ui { child, pty, term: Term::new(w, h), home };
        ui.until("the first frame", |u| u.term.frames > 0);
        ui
    }

    /// Reads what is there. False once rbtop has closed the terminal.
    fn pump(&mut self) -> bool {
        let mut buf = [0u8; 65536];
        loop {
            match self.pty.read(&mut buf) {
                Ok(0) => return false,
                Ok(n) => self.term.feed(&buf[..n]),
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => return true,
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
                Err(_) => return false, // EIO on Linux
            }
        }
    }

    fn until(&mut self, what: &str, ok: impl Fn(&Ui) -> bool) {
        let t = Instant::now();
        loop {
            let open = self.pump();
            if ok(self) {
                return;
            }
            if !open || t.elapsed() > PATIENCE {
                panic!("{} waiting for {what}. Screen:\n{}", if open { "timeout" } else { "rbtop ended" }, self.screen());
            }
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    fn screen(&self) -> String {
        format!("{}\n{}", self.term.shown.join("\n"), self.term.outside)
    }

    fn has(&self, s: &str) -> bool {
        self.term.shown.iter().any(|l| l.contains(s))
    }

    fn see(&mut self, s: &str) {
        self.until(&format!("{s:?}"), |u| u.has(s));
    }

    fn gone(&mut self, s: &str) {
        self.until(&format!("{s:?} to disappear"), |u| !u.has(s));
    }

    fn send(&mut self, keys: &str) {
        let mut b = keys.as_bytes();
        let t = Instant::now();
        while !b.is_empty() {
            match self.pty.write(b) {
                Ok(n) => b = &b[n..],
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock && t.elapsed() < PATIENCE => {
                    self.pump();
                    std::thread::sleep(Duration::from_millis(1));
                }
                Err(e) => panic!("writing keys: {e}"),
            }
        }
    }

    /// Column and row (from 0) of a text.
    fn find(&self, s: &str) -> (usize, usize) {
        for (y, l) in self.term.shown.iter().enumerate() {
            if let Some(b) = l.find(s) {
                return (l[..b].chars().count(), y);
            }
        }
        panic!("no {s:?} on the screen:\n{}", self.screen());
    }

    fn click(&mut self, s: &str) {
        let (x, y) = self.find(s);
        self.send(&format!("\x1b[<0;{};{}M\x1b[<0;{};{}m", x + 1, y + 1, x + 1, y + 1));
    }

    fn resize(&mut self, w: usize, h: usize) {
        self.pump();
        self.term.resize(w, h);
        let ws = winsize(w, h);
        assert_eq!(unsafe { libc::ioctl(self.pty.as_raw_fd(), libc::TIOCSWINSZ as _, &ws) }, 0);
    }

    fn cfg(&self) -> String {
        fs::read_to_string(self.home.join(".config/rbtop/rbtop.cfg")).unwrap()
    }

    fn wait_exit(&mut self) -> ExitStatus {
        let t = Instant::now();
        loop {
            // keep reading: macOS holds an exiting process until its output is read
            self.pump();
            if let Some(s) = self.child.try_wait().unwrap() {
                self.pump();
                return s;
            }
            assert!(t.elapsed() < PATIENCE, "rbtop does not quit. Screen:\n{}", self.screen());
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    fn quit(&mut self, key: &str) {
        self.send(key);
        let s = self.wait_exit();
        assert_eq!(s.code(), Some(0), "{s}");
        for (mode, on) in [(1049, false), (25, true), (7, true), (1000, false), (1006, false)] {
            assert_eq!(self.term.mode(mode), on, "terminal mode {mode} after quitting");
        }
    }

    /// Shows only the process with this argument and selects it.
    fn select(&mut self, v: &mut Victim) {
        assert!(v.alive(), "sleep {} ended by itself", v.arg);
        self.send("f");
        self.send(&v.arg);
        self.send("\r");
        self.see(" 0/1 ");
        self.send("\x1b[B");
        self.see(" 1/1 ");
    }
}

impl Drop for Ui {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let t = Instant::now();
        while !matches!(self.child.try_wait(), Ok(Some(_)) | Err(_)) && t.elapsed() < Duration::from_secs(5) {
            // no pump(): it panics on bad output, and a test may be failing already
            let _ = self.pty.read(&mut [0u8; 65536]);
            std::thread::sleep(Duration::from_millis(1));
        }
        let _ = fs::remove_dir_all(&self.home);
    }
}

// ------------------------------------------------------- processes to signal

/// A process in a group of its own, killed at the end of the test.
struct Victim {
    child: Child,
    arg: String,
}

impl Victim {
    fn new(script: &str) -> Victim {
        // Seconds to sleep, unique so that the filter finds only this one. As a
        // fraction, because sleep on macOS ends at once with a very large number.
        let arg = format!("4000.{:07}{:02}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed));
        let child = if script.is_empty() {
            Command::new("/bin/sleep").arg(&arg).process_group(0).spawn()
        } else {
            Command::new("/bin/sh").args(["-c", script, &arg]).process_group(0).spawn()
        };
        Victim { child: child.unwrap(), arg }
    }

    fn group(&self) -> Option<u32> {
        Some(self.child.id())
    }

    fn alive(&mut self) -> bool {
        self.child.try_wait().unwrap().is_none()
    }

    fn signal(&mut self) -> Option<i32> {
        let t = Instant::now();
        while t.elapsed() < PATIENCE {
            if let Some(s) = self.child.try_wait().unwrap() {
                return s.signal();
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        panic!("the process was not ended");
    }

    /// Waits until the process was stopped (true) or continued (false).
    fn wait_stopped(&self, stopped: bool) {
        let t = Instant::now();
        while t.elapsed() < PATIENCE {
            let mut st = 0;
            let what = if stopped { libc::WUNTRACED } else { libc::WCONTINUED };
            let r = unsafe { libc::waitpid(self.child.id() as i32, &mut st, what | libc::WNOHANG) };
            if r > 0 && (if stopped { libc::WIFSTOPPED(st) } else { libc::WIFCONTINUED(st) }) {
                return;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        panic!("the process was not {}", if stopped { "stopped" } else { "continued" });
    }
}

impl Drop for Victim {
    fn drop(&mut self) {
        unsafe { libc::kill(-(self.child.id() as i32), libc::SIGKILL) };
        let _ = self.child.wait();
    }
}

// ------------------------------------------------------------------ tests

#[test]
fn starts_and_restores_the_terminal() {
    for key in ["q", "\x03"] {
        let mut ui = Ui::start(120, 40, "", &[], None);
        for s in ["cpu", "mem", "net", "processes", "Pid:", "Program:", "Cpu%"] {
            ui.see(s);
        }
        assert!(ui.term.mode(1049) && ui.term.mode(1000) && !ui.term.mode(25));
        ui.quit(key);
        assert!(ui.cfg().contains("update_ms=\"500\""));
    }
}

#[test]
fn without_mouse() {
    let mut ui = Ui::start(80, 24, "mouse=\"false\"\n", &[], None);
    assert!(!ui.term.mode(1000) && !ui.term.mode(1006));
    ui.quit("q");
}

#[test]
fn sigterm_restores_the_terminal() {
    let mut ui = Ui::start(80, 24, "", &[], None);
    unsafe { libc::kill(ui.child.id() as i32, libc::SIGTERM) };
    ui.quit("");
}

/// Nothing to return to here (no shell with job control), so rbtop goes on at once.
#[test]
fn suspend_and_continue() {
    let mut ui = Ui::start(80, 24, "", &[], None);
    ui.send("\x1a");
    ui.until("full-screen mode again", |u| u.term.modes.iter().filter(|m| **m == (1049, true)).count() == 2 && u.term.shown[0].starts_with('╭'));
    ui.send("m");
    ui.see("Quit");
    ui.quit("q");
}

#[test]
fn menu_help_and_options() {
    let mut ui = Ui::start(120, 40, "", &[], None);
    ui.send("m");
    ui.see("Options");
    ui.see("Quit");
    ui.send("\x1b[B\r"); // second entry: help
    ui.see("Description:");
    ui.see("bashtop by aristocratos");
    ui.send("x"); // any key closes it
    ui.gone("Description:");
    ui.send("\x1bOQ"); // F2
    ui.see("color theme");
    ui.send("\x1b[B"); // Down: update_ms
    ui.see("Update time in milliseconds.");
    ui.send("\x1b[C");
    ui.see("+ 600ms -");
    ui.send("o");
    ui.gone("color theme");
    // saved when the options are closed, not only at the end
    assert!(ui.cfg().contains("update_ms=\"600\""), "{}", ui.cfg());
    ui.send("+");
    ui.see("+ 700ms -");
    ui.send("--");
    ui.see("+ 500ms -");
    ui.quit("q");
    assert!(ui.cfg().contains("update_ms=\"500\""));
}

#[test]
fn text_option() {
    let mut ui = Ui::start(120, 40, "", &[], None);
    ui.send("o");
    ui.see("color theme");
    for _ in 0..40 {
        if ui.has("strftime") {
            break;
        }
        let f = ui.term.frames;
        ui.send("\x1b[B");
        ui.until("the next frame", |u| u.term.frames > f);
    }
    ui.see("strftime");
    ui.send("\r\x7f\x7fuhr\r\x1b");
    ui.gone("color theme");
    ui.see("┤uhr├");
    ui.quit("q");
    assert!(ui.cfg().contains("draw_clock=\"uhr\""), "{}", ui.cfg());
}

#[test]
fn language() {
    // by locale, at the smallest size
    let mut ui = Ui::start(80, 24, "", &[("LANG", "de_DE.UTF-8")], None);
    ui.see("prozesse");
    ui.see("Benutzer:");
    ui.quit("q");
    // the option wins and changes the interface at once
    let mut ui = Ui::start(120, 40, "language=\"en\"\n", &[("LANG", "de_DE.UTF-8")], None);
    ui.see("processes");
    ui.send("o");
    for _ in 0..40 {
        if ui.has("Language of the interface.") {
            break;
        }
        let f = ui.term.frames;
        ui.send("\x1b[B");
        ui.until("the next frame", |u| u.term.frames > f);
    }
    ui.see("Language of the interface.");
    ui.send("\x1b[C");
    ui.see("Sprache der Oberfläche.");
    ui.send("\x1b");
    ui.see("prozesse");
    ui.quit("q");
    assert!(ui.cfg().contains("language=\"de\""));
}

#[test]
fn sorting_and_tree() {
    let mut ui = Ui::start(120, 40, "", &[], None);
    ui.see("cpu lazy");
    ui.send("\x1b[C");
    ui.see("cpu responsive");
    ui.send("\x1b[D\x1b[D");
    ui.see("‹ memory ›");
    ui.send("e");
    ui.see("Tree:");
    ui.send("e");
    ui.gone("Tree:");
    ui.quit("q");
    assert!(ui.cfg().contains("proc_sorting=\"memory\""));
}

#[test]
fn mouse() {
    let mut ui = Ui::start(120, 40, "", &[], None);
    ui.click("menu");
    ui.see("Quit");
    ui.send("\x1b");
    ui.gone("Quit");
    ui.click("Program:");
    ui.see("‹ program ›");
    ui.see("Program▲");
    ui.click("Program"); // again: reversed
    ui.see("Program▼");
    ui.click("e tree");
    ui.see("Tree▼");
    ui.see(" 0/");
    let (x, y) = ui.find("Pid:");
    ui.send(&format!("\x1b[<65;{};{}M", x + 1, y + 2)); // wheel down: three rows
    ui.see(" 3/");
    ui.send(&format!("\x1b[<0;{};{}M", x + 1, y + 2)); // first row
    ui.see(" 1/");
    ui.quit("q");
    let cfg = ui.cfg();
    assert!(cfg.contains("proc_reversed=\"true\"") && cfg.contains("proc_tree=\"true\""), "{cfg}");
}

#[test]
fn resizing() {
    let mut ui = Ui::start(120, 40, "", &[], None);
    let framed = |u: &Ui| {
        let (w, h) = (u.term.w, u.term.h);
        u.term.shown.len() == h && u.term.shown[0].starts_with('╭') && u.term.shown[h - 1].chars().nth(w - 1) == Some('╯')
    };
    ui.until("the frame", framed);
    for (w, h) in [(80, 24), (200, 60), (81, 57), (300, 24), (120, 40)] {
        ui.resize(w, h);
        ui.until(&format!("the frame at {w}x{h}"), framed);
    }
    for (w, h) in [(79, 24), (80, 23), (60, 10)] {
        ui.resize(w, h);
        ui.see(&format!("Width = {w} Height = {h}"));
    }
    ui.resize(1, 1);
    ui.resize(100, 30);
    ui.until("the frame again", framed);
    ui.quit("q");
}

#[test]
fn filter_and_details() {
    let mut v = Victim::new("");
    let mut ui = Ui::start(120, 40, "", &[], None);
    ui.select(&mut v);
    ui.send("\r");
    ui.see(&format!("{} sleep", v.child.id()));
    ui.see("Status:");
    ui.send("\r");
    ui.gone("Status:");
    ui.send("c");
    ui.gone("/1 ");
    ui.quit("q");
}

#[test]
fn ends_a_process() {
    for (key, name, sig) in [("t", "SIGTERM - 15", libc::SIGTERM), ("k", "SIGKILL - 9", libc::SIGKILL), ("i", "SIGINT - 2", libc::SIGINT)] {
        let mut v = Victim::new("");
        let mut ui = Ui::start(120, 40, "", &[], v.group());
        ui.select(&mut v);
        ui.send(key);
        ui.see(name);
        ui.send("n"); // no: nothing happens
        ui.gone(name);
        assert!(v.alive());
        ui.send(key);
        ui.see(name);
        ui.send("y");
        ui.see("Success!");
        assert_eq!(v.signal(), Some(sig));
        ui.send("\r");
        ui.gone("Success!");
        ui.quit("q");
    }
}

#[test]
fn pauses_and_resumes() {
    let mut v = Victim::new("");
    let mut ui = Ui::start(120, 40, "", &[], v.group());
    ui.select(&mut v);
    ui.send("p");
    ui.see("SIGSTOP");
    ui.send("\r");
    ui.see("Success!");
    v.wait_stopped(true);
    ui.send("\r");
    ui.gone("Success!");
    ui.send("p");
    ui.see("SIGCONT");
    ui.send("\r");
    ui.see("Success!");
    v.wait_stopped(false);
    ui.send("\r");
    ui.quit("q");
}

#[test]
fn ends_a_process_tree() {
    let mut v = Victim::new("sleep 4000 & sleep 4000 & wait");
    let mut ui = Ui::start(120, 40, "", &[], v.group());
    ui.select(&mut v);
    // the children may still be missing in the first list
    std::thread::sleep(Duration::from_millis(1200));
    ui.send("k");
    ui.see("SIGKILL - 9");
    ui.send("a");
    ui.see("Success! (3 processes)");
    assert_eq!(v.signal(), Some(libc::SIGKILL));
    ui.send("\r");
    ui.quit("q");
}

/// The other tests rely on this one.
#[test]
fn foreign_processes_are_safe() {
    let (mut v, other) = (Victim::new(""), Victim::new(""));
    for group in [None, other.group()] {
        let mut ui = Ui::start(120, 40, "", &[], group);
        ui.select(&mut v);
        for key in ["t", "k"] {
            ui.send(key);
            ui.see("SIG");
            ui.send("a");
            ui.see("refused for pid");
            ui.send("\r");
            ui.gone("refused for pid");
        }
        ui.quit("q");
        assert!(v.alive());
    }
}

/// Random keys, mouse events, garbage and window sizes. rbtop must neither crash
/// nor hang (Ctrl-Z has its own test: in the moment without raw mode the terminal
/// itself echoes what is typed), and Term checks every byte of the output. To repeat a failure:
/// RBTOP_UI_SEED=<seed> cargo test --release random_input
#[test]
fn random_input() {
    let seed = std::env::var("RBTOP_UI_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or_else(|| {
        let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap();
        t.as_nanos() as u64 | 1
    });
    println!("RBTOP_UI_SEED={seed}"); // shown when the test fails
    let mut x = seed;
    let mut rnd = |n: usize| {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        (x >> 11) as usize % n
    };
    const KEYS: &[&str] = &[
        "\x1b", "\r", "\t", "\x7f", "\x1b[A", "\x1b[B", "\x1b[B", "\x1b[C", "\x1b[D", "\x1b[H", "\x1b[F", "\x1b[5~", "\x1b[6~", "\x1b[3~", "\x1b[Z", "\x1bOP", "\x1bOQ",
        "m", "o", "h", "f", "c", "e", "r", "b", "n", "z", "t", "k", "i", "p", "y", "a", "s", "+", "-", "1", "ü", "漢", "😀", "\x1b[", "\x1b[<0;", "\x1b[999999999999;1H", "\x1b[<0;99999;99999M",
    ];
    let mut ui = Ui::start(120, 40, "", &[], None);
    for round in 0..60 {
        for _ in 0..25 {
            match rnd(12) {
                0 => ui.send(&format!("\x1b[<{};{};{}M", [0, 64, 65][rnd(3)], rnd(130), rnd(45))),
                1 => ui.send(&String::from_utf8_lossy(&[rnd(256) as u8]).replace(['\x03', '\x1a', 'q', 'Q'], "")),
                _ => ui.send(KEYS[rnd(KEYS.len())]),
            }
        }
        if rnd(3) == 0 {
            let (w, h) = [(1, 1), (79, 24), (80, 24), (120, 40), (200, 60), (80 + rnd(150), 24 + rnd(50))][rnd(6)];
            ui.resize(w, h);
        }
        let f = ui.term.frames;
        let t = Instant::now();
        while ui.pump() && ui.term.frames == f {
            assert!(t.elapsed() < PATIENCE, "rbtop hangs in round {round}. Screen:\n{}", ui.screen());
            std::thread::sleep(Duration::from_millis(1));
        }
        // "Quit" in the menu is a valid way out
        if let Some(s) = ui.child.try_wait().unwrap() {
            assert_eq!(s.code(), Some(0), "{s} in round {round}. Screen:\n{}", ui.screen());
            ui = Ui::start(120, 40, "", &[], None);
        }
    }
    ui.send("\x1b\x1b"); // ends a half sequence
    std::thread::sleep(Duration::from_millis(100));
    if ui.child.try_wait().unwrap().is_none() {
        ui.quit("\x03");
    }
}
