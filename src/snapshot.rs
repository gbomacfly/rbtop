//! `--once` and `--json`: one measurement without the interface, for screen
//! readers, scripts and logs. Nothing here runs while the interface is used.

use crate::collect::{Battery, Cpu, Disks, Gpus, Mem, Net};
use crate::config::Config;
use crate::draw::{fmt_bytes, fmt_duration, strftime};
use crate::lang::Lang;
use crate::procs::{state_name, Procs};
use crate::term::plain;
use std::fmt::Write as _;
use std::io::Write as _;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq)]
pub enum Format {
    Text,
    Json,
}

/// Rates and cpu usage are differences: this is the time between two readings.
const INTERVAL: Duration = Duration::from_secs(1);
/// nvidia-smi can take a few seconds until its first line.
const GPU_WAIT: Duration = Duration::from_secs(3);

struct Snapshot {
    cfg: Config,
    cpu: Cpu,
    mem: Mem,
    disks: Disks,
    net: Net,
    procs: Procs,
    bat: Battery,
    gpu: Gpus,
    /// seconds since 1970
    time: i64,
}

/// Measure, print, return the exit code.
pub fn run(format: Format, max_procs: Option<usize>) -> i32 {
    let mut s = Snapshot::take();
    s.gpu.shutdown();
    let out = match format {
        Format::Text => s.text(Lang::from_config(&s.cfg), max_procs.unwrap_or(10)),
        Format::Json => s.json(max_procs.unwrap_or(usize::MAX)).to_text() + "\n",
    };
    let mut o = std::io::stdout();
    match o.write_all(out.as_bytes()).and_then(|_| o.flush()) {
        Ok(()) => 0,
        // the reader has seen enough: rbtop --once | head
        Err(e) if e.kind() == std::io::ErrorKind::BrokenPipe => 0,
        Err(e) => {
            eprintln!("rbtop: {e}");
            1
        }
    }
}

impl Snapshot {
    fn take() -> Snapshot {
        let cfg = Config::load();
        let mut s = Snapshot {
            cpu: Cpu::new(&cfg.custom_cpu_name),
            mem: Mem::new(),
            disks: Disks::new(&cfg.disks_filter, cfg.show_net_disks, 1000),
            net: Net::new(&cfg.net_device),
            procs: Procs::new(),
            bat: Battery::new(),
            gpu: Gpus::new(cfg.show_gpu, 1000),
            time: 0,
            cfg,
        };
        s.collect();
        std::thread::sleep(INTERVAL);
        s.collect();
        s.time = unsafe { libc::time(std::ptr::null_mut()) } as i64;
        s.bat.collect();
        let t = Instant::now();
        while s.gpu.pending() && t.elapsed() < GPU_WAIT {
            std::thread::sleep(Duration::from_millis(50));
        }
        s.gpu.collect();
        s.procs.build_rows(&s.cfg.proc_sorting, s.cfg.proc_reversed, false, "");
        if s.cfg.proc_sorting.starts_with("cpu") && !s.cfg.proc_reversed {
            // Not the smoothed value, that needs many readings. Most processes are
            // idle for a second: those with the most memory first, not pid 1, 2, 3.
            let map = &s.procs.map;
            s.procs.rows.sort_by(|a, b| {
                let (a, b) = (&map[&a.pid], &map[&b.pid]);
                b.cpu.total_cmp(&a.cpu).then(b.rss.cmp(&a.rss))
            });
        }
        s
    }

    fn collect(&mut self) {
        self.cpu.collect(self.cfg.check_temp);
        self.mem.collect();
        self.disks.collect();
        self.net.collect();
        self.procs.collect(self.cpu.threads, self.mem.total, false, self.cfg.show_containers);
    }

    /// One fact per line, every value with its name: no tables, boxes or graphs.
    fn text(&self, lang: Lang, max_procs: usize) -> String {
        let mut o = String::with_capacity(4096);
        let t = |en, de| lang.t(en, de);
        // decimal comma in German, so that it is read out correctly
        let num = |s: String| if lang == Lang::De { s.replace('.', ",") } else { s };
        let bytes = |v: f64| num(fmt_bytes(v));
        let size = |v: u64| bytes(v as f64);
        let pct = |v: u64, total: u64| format!("{:.0}%", v as f64 * 100.0 / total.max(1) as f64);
        let (of, used, free) = (t("of", "von"), t("used", "belegt"), t("free", "frei"));
        let usage = t("Usage", "Auslastung");
        let temperature = t("Temperature", "Temperatur");
        let memory = t("Memory", "Speicher");

        let _ = writeln!(o, "rbtop {} {} {}, {}", env!("CARGO_PKG_VERSION"), t("on", "auf"), plain(&hostname()), strftime(t("%Y-%m-%d %H:%M:%S", "%d.%m.%Y %H:%M:%S")));
        let _ = writeln!(o, "{}: {}", t("Uptime", "Laufzeit"), fmt_duration(self.cpu.uptime));

        let c = &self.cpu;
        let _ = writeln!(o, "\nCPU: {}, {} {}", plain(&c.model), c.threads, t("threads", "Threads"));
        let _ = writeln!(o, "{usage}: {:.0}%", c.usage[0]);
        let load = c.load.map(|l| num(format!("{l:.2}")));
        let _ = writeln!(o, "{}: {}", t("Load average", "Durchschnittliche Last"), load.join(t(", ", "; ")));
        if let Some(f) = c.freq {
            let _ = writeln!(o, "{}: {} GHz", t("Frequency", "Takt"), num(format!("{f:.1}")));
        }
        if let Some(v) = c.temp {
            let _ = writeln!(o, "{temperature}: {v:.0}°C");
        }
        let each: Vec<String> = c.usage.iter().skip(1).enumerate().map(|(i, u)| format!("C{i} {u:.0}%")).collect();
        let _ = writeln!(o, "{}: {}", t("Per thread", "Pro Thread"), each.join(", "));
        for (i, g) in self.gpu.stats.iter().enumerate() {
            let _ = write!(o, "\nGPU {i}: {}\n{usage}: {:.0}%\n", plain(&g.name), g.util);
            if g.mem_total > 0 {
                let _ = writeln!(o, "{memory}: {} {of} {}", size(g.mem_used), size(g.mem_total));
            }
            if let Some(v) = g.temp {
                let _ = writeln!(o, "{temperature}: {v:.0}°C");
            }
        }
        if let Some(p) = self.battery() {
            let status = match (lang, self.bat.status.as_str()) {
                (Lang::De, "Charging") => "lädt",
                (Lang::De, "Discharging") => "entlädt",
                (Lang::De, "Full") => "voll",
                (Lang::De, "Not charging") => "lädt nicht",
                (_, s) => s,
            };
            let _ = writeln!(o, "\n{}: {p}%, {}", t("Battery", "Akku"), plain(status));
        }

        let m = &self.mem;
        let _ = writeln!(o, "\n{memory}: {}", size(m.total));
        for (k, v) in [(t("Used", "Belegt"), m.used), (t("Available", "Verfügbar"), m.available), (t("Cached", "Cache"), m.cached), (t("Free", "Frei"), m.free)] {
            let _ = writeln!(o, "{k}: {}, {}", size(v), pct(v, m.total));
        }
        if self.cfg.show_swap && m.swap_total > 0 {
            let _ = writeln!(o, "Swap: {} {of} {} {used}, {}", size(m.swap_used), size(m.swap_total), pct(m.swap_used, m.swap_total));
        }
        if self.cfg.show_swap {
            for z in &m.zram {
                let _ = writeln!(o, "{}: {} {} {} {}", plain(&z.name), size(z.orig), t("of data in", "Daten in"), size(z.used), t("of memory", "Speicher"));
            }
        }

        if !self.disks.list.is_empty() {
            o.push_str("\nDisks:\n");
        }
        for d in &self.disks.list {
            let _ = write!(o, "{}", plain(&d.mount));
            if let Some(r) = &d.remote {
                let _ = write!(o, " {} {}", t("on server", "auf Server"), plain(&r.server));
                if !r.responding || !r.known {
                    let _ = writeln!(o, ": {}", t("no response", "keine Antwort"));
                    continue;
                }
            }
            if d.total == 0 {
                let _ = write!(o, ": {}", t("size unknown", "Größe unbekannt"));
            } else {
                let _ = write!(o, ": {:.0}% {used}, {} {of} {}, {} {free}", d.used_pct, size(d.used), size(d.total), size(d.free));
            }
            if d.io {
                let _ = write!(o, ", {} {}/s, {} {}/s", t("reading", "liest"), bytes(d.read_bps), t("writing", "schreibt"), bytes(d.write_bps));
            }
            o.push('\n');
        }

        let n = &self.net;
        let total = t("total", "gesamt");
        let _ = writeln!(o, "\n{}: {}", t("Network", "Netzwerk"), plain(n.current()));
        let _ = writeln!(o, "Download: {}/s, {total} {}", bytes(n.rx_bps), size(n.rx_total));
        let _ = writeln!(o, "Upload: {}/s, {total} {}", bytes(n.tx_bps), size(n.tx_total));

        let rows = &self.procs.rows;
        let _ = write!(o, "\n{}: {}", t("Processes", "Prozesse"), rows.len());
        if max_procs < rows.len() && max_procs > 0 {
            let sorting = self.cfg.proc_sorting.as_str();
            let by = if sorting.starts_with("cpu") { "cpu" } else { lang.sorting(sorting) };
            let _ = write!(o, ", {} {max_procs} {} {by}{}", t("the first", "die ersten"), t("by", "nach"), if self.cfg.proc_reversed { t(", reversed", ", umgekehrt") } else { "" });
        }
        o.push('\n');
        let scale = if self.cfg.proc_per_core { self.cpu.threads as f32 } else { 1.0 };
        for p in rows.iter().take(max_procs).filter_map(|r| self.procs.map.get(&r.pid)) {
            let (cpu, mem) = (num(format!("{:.1}", p.cpu * scale)), num(format!("{:.1}", p.mem_pct)));
            let _ = write!(o, "{}, {} {}, {} {}, {} {cpu}%, {} {mem}%, {}", plain(&p.name), t("pid", "PID"), p.pid, t("user", "Benutzer"), plain(&self.procs.user(p.uid)), t("cpu", "CPU"), t("memory", "Speicher"), size(p.rss));
            if let Some(c) = &p.container {
                let _ = write!(o, ", {} {}", t("container", "Container"), plain(c));
            }
            o.push('\n');
        }
        o
    }

    fn battery(&self) -> Option<u8> {
        if self.cfg.show_battery { self.bat.percent } else { None }
    }

    /// Units are part of the names. Values that are not known are null.
    fn json(&self, max_procs: usize) -> Json {
        use Json::*;
        let (c, m, n) = (&self.cpu, &self.mem, &self.net);
        let opt = |v: Option<f32>| v.map_or(Null, |v| Num(v as f64));
        let text = |v: &str| Str(v.to_string());
        let threads = c.threads as f32;
        let disks = self.disks.list.iter().map(|d| {
            let responding = d.remote.as_ref().map_or(true, |r| r.responding && r.known);
            let known = responding && d.total > 0;
            let size = |v: u64| if known { Int(v) } else { Null };
            let rate = |v: f64| if d.io { Num(v) } else { Null };
            Obj(vec![
                ("name", text(&d.name)),
                ("mount", text(&d.mount)),
                ("server", d.remote.as_ref().map_or(Null, |r| text(&r.server))),
                ("responding", Bool(responding)),
                ("total_bytes", size(d.total)),
                ("used_bytes", size(d.used)),
                ("free_bytes", size(d.free)),
                ("used_percent", if known { Num(d.used_pct as f64) } else { Null }),
                ("read_bytes_per_s", rate(d.read_bps)),
                ("write_bytes_per_s", rate(d.write_bps)),
            ])
        });
        let gpus = self.gpu.stats.iter().map(|g| {
            Obj(vec![
                ("name", text(&g.name)),
                ("usage_percent", Num(g.util as f64)),
                ("memory_used_bytes", Int(g.mem_used)),
                ("memory_total_bytes", if g.mem_total > 0 { Int(g.mem_total) } else { Null }),
                ("temperature_c", opt(g.temp)),
            ])
        });
        let procs = self.procs.rows.iter().take(max_procs).filter_map(|r| self.procs.map.get(&r.pid)).map(|p| {
            Obj(vec![
                ("pid", Int(p.pid.max(0) as u64)),
                ("ppid", Int(p.ppid.max(0) as u64)),
                ("name", text(&p.name)),
                ("command", text(&p.cmd)),
                ("user", Str(self.procs.user(p.uid))),
                ("state", text(state_name(p.state))),
                ("threads", Int(p.threads as u64)),
                ("nice", Num(p.nice as f64)),
                ("cpu_percent", Num(p.cpu as f64)),
                ("cpu_percent_of_core", Num((p.cpu * threads) as f64)),
                ("memory_percent", Num(p.mem_pct as f64)),
                ("memory_bytes", Int(p.rss)),
                ("elapsed_s", Num((c.uptime - p.start as f64 / self.procs.clk_tck()).max(0.0))),
                ("container", p.container.as_ref().map_or(Null, |c| text(c))),
            ])
        });
        Obj(vec![
            ("rbtop", text(env!("CARGO_PKG_VERSION"))),
            ("host", Str(hostname())),
            ("os", text(std::env::consts::OS)),
            ("time", Int(self.time.max(0) as u64)),
            ("uptime_s", Num(c.uptime)),
            ("cpu", Obj(vec![
                ("model", text(&c.model)),
                ("threads", Int(c.threads as u64)),
                ("usage_percent", Num(c.usage[0] as f64)),
                ("thread_usage_percent", Arr(c.usage.iter().skip(1).map(|&u| Num(u as f64)).collect())),
                ("load_average", Arr(c.load.iter().map(|&l| Num(l as f64)).collect())),
                ("frequency_ghz", opt(c.freq)),
                ("temperature_c", opt(c.temp)),
                ("thread_temperature_c", if c.has_core_temps() { Arr(c.core_temps.iter().map(|&t| opt(t)).collect()) } else { Null }),
            ])),
            ("memory", Obj(vec![
                ("total_bytes", Int(m.total)),
                ("used_bytes", Int(m.used)),
                ("available_bytes", Int(m.available)),
                ("cached_bytes", Int(m.cached)),
                ("free_bytes", Int(m.free)),
                ("swap_total_bytes", Int(m.swap_total)),
                ("swap_used_bytes", Int(m.swap_used)),
                ("swap_free_bytes", Int(m.swap_free)),
            ])),
            ("zram", Arr(m.zram.iter().map(|z| Obj(vec![("name", text(&z.name)), ("data_bytes", Int(z.orig)), ("compressed_bytes", Int(z.compr)), ("memory_bytes", Int(z.used))])).collect())),
            ("disks", Arr(disks.collect())),
            ("network", Obj(vec![
                ("interface", if n.devs.is_empty() { Null } else { text(n.current()) }),
                ("download_bytes_per_s", Num(n.rx_bps)),
                ("upload_bytes_per_s", Num(n.tx_bps)),
                ("download_total_bytes", Int(n.rx_total)),
                ("upload_total_bytes", Int(n.tx_total)),
            ])),
            ("gpus", Arr(gpus.collect())),
            ("battery", self.battery().map_or(Null, |p| Obj(vec![("percent", Int(p as u64)), ("status", text(&self.bat.status))]))),
            ("process_count", Int(self.procs.rows.len() as u64)),
            ("processes", Arr(procs.collect())),
        ])
    }
}

fn hostname() -> String {
    let mut b = [0u8; 256];
    if unsafe { libc::gethostname(b.as_mut_ptr() as *mut libc::c_char, b.len() - 1) } != 0 {
        return "unknown".into();
    }
    let n = b.iter().position(|&c| c == 0).unwrap_or(0);
    String::from_utf8_lossy(&b[..n]).into_owned()
}

enum Json {
    Null,
    Bool(bool),
    Int(u64),
    /// written with at most two decimals
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(&'static str, Json)>),
}

impl Json {
    fn to_text(&self) -> String {
        let mut o = String::with_capacity(1 << 16);
        self.write(&mut o);
        o
    }

    fn write(&self, o: &mut String) {
        match self {
            Json::Null => o.push_str("null"),
            Json::Bool(b) => o.push_str(if *b { "true" } else { "false" }),
            Json::Int(v) => {
                let _ = write!(o, "{v}");
            }
            Json::Num(v) if v.is_finite() => {
                // + 0.0 turns -0 into 0
                let _ = write!(o, "{}", (v * 100.0).round() / 100.0 + 0.0);
            }
            Json::Num(_) => o.push_str("null"),
            Json::Str(s) => quote(s, o),
            Json::Arr(v) => {
                o.push('[');
                for (i, x) in v.iter().enumerate() {
                    if i > 0 {
                        o.push(',');
                    }
                    x.write(o);
                }
                o.push(']');
            }
            Json::Obj(v) => {
                o.push('{');
                for (i, (k, x)) in v.iter().enumerate() {
                    if i > 0 {
                        o.push(',');
                    }
                    quote(k, o);
                    o.push(':');
                    x.write(o);
                }
                o.push('}');
            }
        }
    }
}

/// Everything invisible is escaped, not only what JSON asks for: C1 controls and
/// bidi overrides in a process name must not reach a terminal.
fn quote(s: &str, o: &mut String) {
    o.push('"');
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            c if c.is_control() || matches!(c as u32, 0x061c | 0x200b..=0x200f | 0x2028..=0x202e | 0x2066..=0x2069 | 0xfeff) => {
                let _ = write!(o, "\\u{:04x}", c as u32);
            }
            c => o.push(c),
        }
    }
    o.push('"');
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_text() {
        let j = Json::Obj(vec![
            ("a", Json::Str("q\" b\\ n\n c1\u{9b} bidi\u{202e} ü€😀".into())),
            ("b", Json::Arr(vec![Json::Int(u64::MAX), Json::Num(1.005), Json::Num(-0.001), Json::Num(f64::NAN), Json::Num(1e15), Json::Null, Json::Bool(true)])),
            ("c", Json::Obj(vec![])),
        ]);
        assert_eq!(j.to_text(), r#"{"a":"q\" b\\ n\u000a c1\u009b bidi\u202e ü€😀","b":[18446744073709551615,1,0,null,1000000000000000,null,true],"c":{}}"#);
    }

    #[test]
    fn snapshot_of_this_machine() {
        let s = Snapshot::take();
        let t = s.text(Lang::En, 3);
        let de = s.text(Lang::De, 3);
        assert!(de.contains("\nSpeicher: ") && de.lines().count() == t.lines().count(), "{de}");
        assert!(!t.contains('\x1b') && t.contains("\nMemory: ") && t.contains("\nProcesses: "), "{t}");
        let after = t.split("\nProcesses: ").nth(1).unwrap();
        assert!((2..=4).contains(&after.lines().count()), "{after}");
        assert!(s.json(usize::MAX).to_text().contains(&format!("\"pid\":{},", std::process::id())));
    }
}
