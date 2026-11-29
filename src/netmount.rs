//! Network mounts (NFS, SMB/CIFS, sshfs, rclone, ...): free/used space is read
//! in the background, one small thread per mount.
//!
//! `statvfs()` on a network mount waits for the server. If the server stops
//! answering, the call can block for minutes, on Linux "hard" NFS mounts
//! forever. rbtop must never freeze because of that, so the main thread only
//! ever reads the last value a worker thread delivered, plus how long the
//! current call has been running ("no response" after `STALL`).
//!
//! A worker that hangs in the kernel cannot be killed; it ends by itself once
//! the call returns. While it hangs, a re-appearing mount of the same path
//! reuses it instead of starting another thread, so a flapping, dead server
//! cannot pile up threads.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// A call running longer than this marks the mount as not responding.
pub const STALL: Duration = Duration::from_secs(3);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Space {
    pub total: u64,
    pub used: u64,
    pub free: u64,
}

impl Space {
    pub fn used_pct(&self) -> f32 {
        if self.used + self.free > 0 {
            self.used as f32 * 100.0 / (self.used + self.free) as f32
        } else {
            0.0
        }
    }
}

#[derive(Default)]
struct State {
    last: Option<Space>,
    /// set while a statvfs call is running
    busy_since: Option<Instant>,
}

struct Slot {
    state: Mutex<State>,
    /// the mount went away: the worker ends after its current call
    stop: AtomicBool,
    /// the worker thread is still running (possibly stuck in the kernel)
    alive: AtomicBool,
    /// to wake the worker from its sleep when it should stop
    thread: std::sync::OnceLock<std::thread::Thread>,
}

impl Slot {
    fn stop(&self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(t) = self.thread.get() {
            t.unpark();
        }
    }
}

/// Network mount info shown in the disks box.
pub struct Remote {
    /// short server name ("nas")
    pub server: String,
    /// false while the server does not answer (see STALL)
    pub responding: bool,
    /// a value has arrived at least once
    pub known: bool,
}

impl Remote {
    pub fn new(source: &str) -> Remote {
        Remote { server: server_name(source), responding: true, known: false }
    }

    /// Apply the worker's latest reading to the disk values.
    pub fn update(&mut self, r: Reading, total: &mut u64, used: &mut u64, free: &mut u64, used_pct: &mut f32) {
        self.responding = r.responding;
        if let Some(sp) = r.space {
            self.known = true;
            (*total, *used, *free, *used_pct) = (sp.total, sp.used, sp.free, sp.used_pct());
        }
    }
}

/// What the main thread gets for one mount.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reading {
    /// last known space (None: no answer yet)
    pub space: Option<Space>,
    /// false: the current call has been running longer than STALL
    pub responding: bool,
}

pub type StatFn = fn(&str) -> Option<Space>;

pub struct NetWatch {
    slots: HashMap<String, Arc<Slot>>,
    /// poll interval in ms, shared with the workers (follows update_ms)
    interval: Arc<AtomicU64>,
    stat: StatFn,
}

impl NetWatch {
    pub fn new(interval_ms: u64) -> NetWatch {
        NetWatch::with_stat(interval_ms, statvfs_space)
    }

    /// `stat` is replaceable for tests (a call that blocks on purpose).
    pub fn with_stat(interval_ms: u64, stat: StatFn) -> NetWatch {
        NetWatch { slots: HashMap::new(), interval: Arc::new(AtomicU64::new(interval_ms)), stat }
    }

    pub fn set_interval(&self, ms: u64) {
        self.interval.store(ms, Ordering::Relaxed);
    }

    /// Start workers for new mounts, stop those of vanished ones.
    pub fn sync<'a>(&mut self, mounts: impl IntoIterator<Item = &'a str>) {
        let want: Vec<&str> = mounts.into_iter().collect();
        for (path, slot) in &self.slots {
            if !want.contains(&path.as_str()) {
                slot.stop();
            }
        }
        // forget stopped workers that have ended
        self.slots.retain(|_, s| !s.stop.load(Ordering::Relaxed) || s.alive.load(Ordering::Relaxed));
        for path in want {
            match self.slots.get(path) {
                // mount came back while its old worker still runs (or hangs): reuse it
                Some(s) if s.alive.load(Ordering::Relaxed) => s.stop.store(false, Ordering::Relaxed),
                Some(_) | None => {
                    if let Some(slot) = self.spawn(path) {
                        self.slots.insert(path.to_string(), slot);
                    }
                }
            }
        }
    }

    fn spawn(&self, path: &str) -> Option<Arc<Slot>> {
        let slot = Arc::new(Slot { state: Mutex::new(State::default()), stop: AtomicBool::new(false), alive: AtomicBool::new(true), thread: std::sync::OnceLock::new() });
        let (s, interval, stat, p) = (Arc::clone(&slot), Arc::clone(&self.interval), self.stat, path.to_string());
        let spawned = std::thread::Builder::new().name("rbtop-netfs".into()).stack_size(64 * 1024).spawn(move || {
            while !s.stop.load(Ordering::Relaxed) {
                if let Ok(mut st) = s.state.lock() {
                    st.busy_since = Some(Instant::now());
                }
                let r = stat(&p);
                if let Ok(mut st) = s.state.lock() {
                    st.busy_since = None;
                    if r.is_some() {
                        st.last = r;
                    }
                }
                // one sleep for the whole interval (stop() unparks it): waking up
                // every 100 ms to check the flag doubled rbtop's idle CPU
                let until = Instant::now() + Duration::from_millis(interval.load(Ordering::Relaxed).max(500));
                while !s.stop.load(Ordering::Relaxed) {
                    let now = Instant::now();
                    if now >= until {
                        break;
                    }
                    std::thread::park_timeout(until - now);
                }
            }
            s.alive.store(false, Ordering::Relaxed);
        });
        let handle = spawned.ok()?;
        let _ = slot.thread.set(handle.thread().clone());
        Some(slot)
    }

    pub fn get(&self, path: &str) -> Reading {
        let Some(slot) = self.slots.get(path) else { return Reading { space: None, responding: true } };
        let Ok(st) = slot.state.lock() else { return Reading { space: None, responding: false } };
        let responding = st.busy_since.map_or(true, |t| t.elapsed() < STALL);
        Reading { space: st.last, responding }
    }

    /// Worker threads that are running right now (for tests).
    #[cfg(test)]
    fn alive(&self) -> usize {
        self.slots.values().filter(|s| s.alive.load(Ordering::Relaxed)).count()
    }
}

impl Drop for NetWatch {
    fn drop(&mut self) {
        for s in self.slots.values() {
            s.stop();
        }
    }
}

#[cfg(not(target_os = "macos"))]
fn statvfs_space(path: &str) -> Option<Space> {
    let c = std::ffi::CString::new(path).ok()?;
    let mut s: libc::statvfs = unsafe { std::mem::zeroed() };
    if unsafe { libc::statvfs(c.as_ptr(), &mut s) } != 0 {
        return None;
    }
    #[allow(clippy::unnecessary_cast)] // field types differ between targets
    let (fr, blocks, bfree, bavail) = (s.f_frsize as u64, s.f_blocks as u64, s.f_bfree as u64, s.f_bavail as u64);
    Some(Space { total: blocks * fr, used: blocks.saturating_sub(bfree) * fr, free: bavail * fr })
}

/// macOS: statfs, not statvfs. statvfs has 32-bit block counts there, so a
/// share of a few TB wraps around (a 13T NAS showed 647G total, 0 used,
/// 3.1T free). statfs has 64-bit counts, like getmntinfo for the local disks.
#[cfg(target_os = "macos")]
fn statvfs_space(path: &str) -> Option<Space> {
    let c = std::ffi::CString::new(path).ok()?;
    let mut s: libc::statfs = unsafe { std::mem::zeroed() };
    if unsafe { libc::statfs(c.as_ptr(), &mut s) } != 0 {
        return None;
    }
    let bs = s.f_bsize as u64;
    Some(Space { total: s.f_blocks * bs, used: s.f_blocks.saturating_sub(s.f_bfree) * bs, free: s.f_bavail * bs })
}

/// Short server name for display, from the mount source:
/// `nas:/export/x` -> `nas`, `//nas.local/share` -> `nas`, `user@host:path` -> `host`,
/// `//GUEST:@nas._smb._tcp.local/share` -> `nas`, `192.168.1.10:/vol` -> `192.168.1.10`,
/// `gdrive:` (rclone remote) -> `gdrive`.
pub fn server_name(source: &str) -> String {
    let s = source.trim();
    // URL (WebDAV: https://host:8443/path): the host part
    if let Some((_, rest)) = s.split_once("://") {
        let authority = rest.split('/').next().unwrap_or(rest);
        let host = authority.rsplit('@').next().unwrap_or(authority);
        let host = match host.strip_prefix('[') {
            Some(v6) => v6.split(']').next().unwrap_or(v6),
            None => host.split(':').next().unwrap_or(host),
        };
        return short_host(host);
    }
    let host = if let Some(r) = s.strip_prefix("//").or_else(|| s.strip_prefix("\\\\")) {
        // SMB: //[user[:pass]@]host/share
        let r = r.split(['/', '\\']).next().unwrap_or(r);
        r.rsplit('@').next().unwrap_or(r)
    } else if let Some(r) = s.strip_prefix('[') {
        // NFS with IPv6 literal: [fd00::1]:/export
        return r.split(']').next().unwrap_or(r).to_string();
    } else {
        // host:path (NFS, sshfs, rclone remote)
        let h = s.split(':').next().unwrap_or(s);
        h.rsplit('@').next().unwrap_or(h)
    };
    short_host(host)
}

/// An IP address in full, a host name without its domain. macOS writes Bonjour
/// names URL-encoded ("gbodocker%20-%20SMB%5C%2FCIFS._smb._tcp.local."): those
/// are decoded and cut at the service type ("gbodocker - SMB/CIFS").
fn short_host(host: &str) -> String {
    let host = percent_decode(host);
    if host.parse::<std::net::IpAddr>().is_ok() {
        return host;
    }
    if let Some(i) = host.find("._") {
        return host[..i].replace("\\/", "/").replace("\\.", ".");
    }
    host.split('.').next().unwrap_or(&host).to_string()
}

/// "%20" -> " "; invalid sequences are kept as they are.
fn percent_decode(s: &str) -> String {
    if !s.contains('%') {
        return s.to_string();
    }
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let hex = |c: u8| (c as char).to_digit(16);
        if b[i] == b'%' && i + 2 < b.len() {
            if let (Some(h), Some(l)) = (hex(b[i + 1]), hex(b[i + 2])) {
                out.push((h * 16 + l) as u8);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn server_names() {
        assert_eq!(server_name("nas:/export/media"), "nas");
        assert_eq!(server_name("nas.fritz.box:/export/media"), "nas");
        assert_eq!(server_name("192.168.1.10:/volume1/data"), "192.168.1.10");
        assert_eq!(server_name("[fd00::1]:/export"), "fd00::1");
        assert_eq!(server_name("//nas/share"), "nas");
        assert_eq!(server_name("//sascha@nas.local/share"), "nas");
        assert_eq!(server_name("//GUEST:@NAS._smb._tcp.local/Public"), "NAS");
        assert_eq!(server_name("\\\\nas\\share"), "nas");
        assert_eq!(server_name("root@pve:/mnt/data"), "pve");
        assert_eq!(server_name("gdrive:"), "gdrive");
        assert_eq!(server_name("https://192.168.178.84/remote.php/dav/files/sascha"), "192.168.178.84");
        assert_eq!(server_name("https://user@cloud.example.org:8443/dav"), "cloud");
        assert_eq!(server_name("http://[fd00::2]:8080/dav"), "fd00::2");
        assert_eq!(server_name("//macfly@gbodocker.local./raid"), "gbodocker");
        assert_eq!(server_name("https://192.168.178.84:3923/"), "192.168.178.84");
        assert_eq!(server_name("//macfly@gbodocker%20-%20SMB%5C%2FCIFS._smb._tcp.local./TimeMachine"), "gbodocker - SMB/CIFS");
        assert_eq!(server_name("//nas%2/x"), "nas%2");
        assert_eq!(server_name("//n%41s/x"), "nAs");
    }

    fn fixed(_: &str) -> Option<Space> {
        Some(Space { total: 100, used: 40, free: 60 })
    }

    static HANG: AtomicBool = AtomicBool::new(false);
    fn hangs_while_flag(_: &str) -> Option<Space> {
        while HANG.load(Ordering::Relaxed) {
            std::thread::sleep(Duration::from_millis(20));
        }
        Some(Space { total: 100, used: 90, free: 10 })
    }

    fn wait_until(mut f: impl FnMut() -> bool) -> bool {
        let t = Instant::now();
        while t.elapsed() < Duration::from_secs(10) {
            if f() {
                return true;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        false
    }

    #[test]
    fn reads_in_background() {
        let mut w = NetWatch::with_stat(500, fixed);
        assert_eq!(w.get("/mnt/a"), Reading { space: None, responding: true });
        w.sync(["/mnt/a"]);
        assert!(wait_until(|| w.get("/mnt/a").space.is_some()));
        assert_eq!(w.get("/mnt/a").space.map(|s| s.used_pct()), Some(40.0));
        // unmounted: the worker ends and is forgotten
        w.sync([]);
        assert!(wait_until(|| {
            w.sync([]);
            w.alive() == 0
        }));
    }

    #[test]
    fn hung_mount_is_reported_and_never_blocks() {
        HANG.store(true, Ordering::Relaxed);
        let mut w = NetWatch::with_stat(500, hangs_while_flag);
        w.sync(["/mnt/dead"]);
        // the main thread is never blocked: get() returns at once
        let t = Instant::now();
        let r = w.get("/mnt/dead");
        assert!(t.elapsed() < Duration::from_millis(50));
        assert_eq!(r.space, None);
        assert!(wait_until(|| !w.get("/mnt/dead").responding));
        // mount flaps while the worker hangs: no second thread
        for _ in 0..5 {
            w.sync([]);
            w.sync(["/mnt/dead"]);
        }
        assert_eq!(w.alive(), 1);
        // server answers again
        HANG.store(false, Ordering::Relaxed);
        assert!(wait_until(|| w.get("/mnt/dead").responding && w.get("/mnt/dead").space.is_some()));
        assert_eq!(w.alive(), 1);
    }
}
