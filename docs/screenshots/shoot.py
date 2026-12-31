#!/usr/bin/env python3
"""Take the screenshots in docs/ (English and German).

    cargo build --release
    pip install pyte pillow
    sudo python3 docs/screenshots/shoot.py [--chrome PATH] [name ...]

Linux only, needs root, gcc and Chrome or Chromium. rbtop itself is the real
release build, but it runs on an invented computer: in a mount namespace of its
own, /proc, /sys, /etc/passwd and the Docker folder are replaced by plain files
that this script keeps updating. So no name of a real machine, process or
network ends up in a picture, and the pictures can be repeated after changes.
"""
import argparse, fcntl, html, math, os, pty, re, select, shutil, signal, struct, subprocess, sys, tempfile, termios, threading, time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DOCS = ROOT / "docs"
CORES, TICK = 8, 10000  # a fine clock tick, so that 100 ms steps give smooth graphs
GB = 1 << 30
UPTIME = 12 * 86400 + 5 * 3600 + 1234

# Same calls as on a real system, only the sizes of the invented disks and the
# clock tick come from here.
SHIM = r"""
#define _GNU_SOURCE
#include <dlfcn.h>
#include <string.h>
#include <sys/statvfs.h>
#include <unistd.h>
static const struct { const char *path; unsigned long total, free; } D[] = {
  {"/", 234, 151}, {"/home", 931, 402}, {"/mnt/backup", 14901, 5215}, {"/mnt/media", 14901, 2980}, {0, 0, 0}};
int statvfs(const char *p, struct statvfs *s) {
  for (int i = 0; D[i].path; i++)
    if (!strcmp(p, D[i].path)) {
      memset(s, 0, sizeof *s);
      s->f_bsize = s->f_frsize = 1 << 20;
      s->f_blocks = D[i].total << 10;
      s->f_bfree = s->f_bavail = D[i].free << 10;
      return 0;
    }
  return -1;
}
int statvfs64(const char *p, struct statvfs64 *s) { return statvfs(p, (struct statvfs *)s); }
long sysconf(int n) {
  static long (*real)(int);
  if (!real) real = dlsym(RTLD_NEXT, "sysconf");
  return n == _SC_CLK_TCK ? TICK : n == _SC_NPROCESSORS_CONF ? CORES : real(n);
}
"""

USERS = {"root": 0, "www-data": 33, "postgres": 70, "redis": 999, "alex": 1000}
CONTAINERS = {"jellyfin": "a1", "postgres": "b2", "nextcloud": "c3", "redis": "d4", "grafana": "e5"}
wave = lambda t, period, shift=0.0: 0.5 + 0.5 * math.sin(2 * math.pi * (t / period + shift))
# pid, parent, name, command line, user, threads, MiB, container, share of the whole cpu in %
PROCS = [
    (1, 0, "systemd", "/sbin/init", "root", 1, 13, None, 0),
    (412, 1, "systemd-journal", "/usr/lib/systemd/systemd-journald", "root", 1, 41, None, 0.1),
    (655, 1, "NetworkManager", "/usr/sbin/NetworkManager --no-daemon", "root", 3, 19, None, 0),
    (701, 1, "sshd", "/usr/sbin/sshd -D", "root", 1, 9, None, 0),
    (733, 1, "containerd", "/usr/bin/containerd", "root", 14, 62, None, 0.2),
    (790, 1, "dockerd", "/usr/bin/dockerd -H fd://", "root", 19, 104, None, 0.3),
    (1204, 733, "containerd-shim", "/usr/bin/containerd-shim-runc-v2 -namespace moby", "root", 12, 14, None, 0),
    (1231, 1204, "jellyfin", "/usr/lib/jellyfin/jellyfin --datadir /config", "alex", 38, 612, "jellyfin", 2.1),
    (1322, 733, "containerd-shim", "/usr/bin/containerd-shim-runc-v2 -namespace moby", "root", 12, 14, None, 0),
    (1340, 1322, "postgres", "postgres -D /var/lib/postgresql/data", "postgres", 1, 148, "postgres", 0.4),
    (1388, 1340, "postgres", "postgres: nextcloud nextcloud [local] SELECT", "postgres", 1, 96, "postgres", 3.4),
    (1405, 733, "containerd-shim", "/usr/bin/containerd-shim-runc-v2 -namespace moby", "root", 11, 13, None, 0),
    (1422, 1405, "redis-server", "redis-server *:6379", "redis", 6, 34, "redis", 0.6),
    (1490, 733, "containerd-shim", "/usr/bin/containerd-shim-runc-v2 -namespace moby", "root", 12, 14, None, 0),
    (1511, 1490, "apache2", "apache2 -DFOREGROUND", "root", 1, 58, "nextcloud", 0.1),
    (1533, 1511, "apache2", "apache2 -DFOREGROUND", "www-data", 1, 131, "nextcloud", 2.7),
    (1534, 1511, "apache2", "apache2 -DFOREGROUND", "www-data", 1, 127, "nextcloud", 1.6),
    (1602, 733, "containerd-shim", "/usr/bin/containerd-shim-runc-v2 -namespace moby", "root", 11, 13, None, 0),
    (1620, 1602, "grafana", "grafana server --homepath=/usr/share/grafana", "alex", 17, 187, "grafana", 0.8),
    (2210, 1, "systemd", "/usr/lib/systemd/systemd --user", "alex", 1, 12, None, 0),
    (2301, 2210, "tmux: server", "tmux new -s work", "alex", 1, 8, None, 0.1),
    (2302, 2301, "zsh", "-zsh", "alex", 1, 7, None, 0),
    (2360, 2301, "zsh", "-zsh", "alex", 1, 7, None, 0),
    (2398, 2360, "nvim", "nvim src/main.rs", "alex", 2, 46, None, 0.3),
    (8120, 2302, "cargo", "cargo build --release", "alex", 9, 92, None, 0.5),
    (8144, 8120, "rustc", "rustc --crate-name demo --edition=2021 src/main.rs", "alex", 12, 734, None, lambda t: 5 + 30 * wave(t, 2.3) * wave(t, 7, 0.2)),
    (8302, 2302, "rbtop", "rbtop", "alex", 3, 3, None, 0.1),
    (7718, 1231, "ffmpeg", "ffmpeg -hwaccel cuda -i /media/movie.mkv -c:v h264_nvenc -f hls /cache/stream.m3u8", "alex", 21, 438, "jellyfin", lambda t: 8 + 14 * wave(t, 3.1, 0.4) + 7 * wave(t, 0.9)),
]
share = lambda p, t: p[8](t) if callable(p[8]) else p[8] * (0.6 + 0.8 * wave(t, 3 + p[0] % 5, p[0] / 7))
gpu = lambda t: 16 + 46 * wave(t, 4.3, 0.1) + 16 * wave(t, 1.3)
rx = lambda t: 1e6 * (4 + 34 * wave(t, 1.9) * wave(t, 6.1, 0.3))  # bytes per second
tx = lambda t: 1e6 * (0.8 + 5.5 * wave(t, 1.4, 0.5) * wave(t, 4.7))


class Demo:
    """The files behind the invented computer, updated by a thread."""

    def __init__(self, base):
        self.base, self.t0, self.stop = base, time.monotonic(), False
        self.phase, self.speed = 0.0, 1.0  # place on the load curves, and how fast it moves
        self.last, self.ticks = 0.0, {p[0]: int(share(p, 0) * TICK * 40) for p in PROCS}
        self.core = [[10**9, 5 * 10**9] for _ in range(CORES)]
        self.net, self.io = [310 * GB, 48 * GB], {"nvme0n1p2": [10**9, 10**9], "sda1": [10**9, 10**9], "nas": [10**9, 10**9], "ffmpeg": [3 * GB, 10**9]}
        self.static()
        self.update()
        self.thread = threading.Thread(target=self.run, daemon=True)
        self.thread.start()

    def put(self, path, text):
        p = self.base / path
        p.parent.mkdir(parents=True, exist_ok=True)
        tmp = p.with_name(".new")  # rename: rbtop never reads half a file
        tmp.write_text(text)
        tmp.rename(p)

    def static(self):
        self.put("proc/cpuinfo", "model name\t: AMD Ryzen 7 5700G with Radeon Graphics\n")
        self.put("proc/mounts", "/dev/nvme0n1p2 / ext4 rw 0 0\n/dev/sda1 /home ext4 rw 0 0\nnas:/backup /mnt/backup nfs4 rw 0 0\nnas:/media /mnt/media nfs4 rw 0 0\n")
        self.put("proc/net/route", "Iface\tDestination\neth0\t00000000\t0101A8C0\n")
        self.put("etc/passwd", "".join(f"{n}:x:{u}:{u}::/:/bin/sh\n" for n, u in USERS.items()))
        self.put("sys/class/hwmon/hwmon0/name", "k10temp\n")
        self.put("sys/class/hwmon/hwmon0/temp1_label", "Tctl\n")
        self.put("sys/class/drm/card0/device/mem_info_vram_total", str(12 * GB))
        (self.base / "sys/block").mkdir()
        for n, c in CONTAINERS.items():
            self.put(f"docker/{c * 32}/config.v2.json", '{"Name":"/%s"}' % n)
        for pid, _, _, cmd, user, _, _, ct, _ in PROCS:
            self.put(f"proc/{pid}/cmdline", cmd.replace(" ", "\0") + "\0")
            self.put(f"proc/{pid}/cgroup", f"0::/system.slice/docker-{CONTAINERS[ct] * 32}.scope\n" if ct else "0::/init.scope\n")
            os.chown(self.base / f"proc/{pid}", USERS[user], USERS[user])

    def update(self):
        real = time.monotonic() - self.t0
        dt, self.last = real - self.last, real
        self.phase += dt * self.speed
        t = self.phase
        total = sum(share(p, t) for p in PROCS) + 1.5
        weights = [0.45 + 1.1 * wave(t, 1.1 + i * 0.3, i * 0.37) for i in range(CORES)]
        for c, w in zip(self.core, weights):
            busy = min(97, total * w * CORES / sum(weights)) / 100
            c[0] += int(busy * dt * TICK)
            c[1] += int((1 - busy) * dt * TICK)
        line = lambda n, b, i: f"{n} {b} 0 0 {i} 0 0 0 0 0 0\n"
        self.put("proc/stat", line("cpu", sum(c[0] for c in self.core), sum(c[1] for c in self.core)) + "".join(line(f"cpu{i}", *c) for i, c in enumerate(self.core)))
        self.put("proc/uptime", f"{UPTIME + real:.2f} 0\n")
        self.put("proc/loadavg", "3.42 2.87 2.31 3/612 8302\n")
        kb = lambda g: int(g * (1 << 20))
        self.put("proc/meminfo", f"MemTotal: {kb(31.3)} kB\nMemFree: {kb(6.4)} kB\nMemAvailable: {kb(20.6 + 0.4 * wave(t, 9))} kB\nCached: {kb(13.2)} kB\nSwapTotal: {kb(8)} kB\nSwapFree: {kb(7.4)} kB\n")
        self.net[0] += int(rx(t) * dt)
        self.net[1] += int(tx(t) * dt)
        self.put("proc/net/dev", "a\nb\n" + f"eth0: {self.net[0]} 0 0 0 0 0 0 0 {self.net[1]} 0 0 0 0 0 0 0\n")
        for name, (r, w) in {"nvme0n1p2": (2.1e6, 14.6e6), "sda1": (0, 3.4e6), "nas": (18.7e6, 0), "ffmpeg": (18.7e6, 2.3e6)}.items():
            self.io[name][0] += int(r * dt)
            self.io[name][1] += int(w * dt)
        self.put("proc/diskstats", "".join(f"8 {i} {n} 1 0 {self.io[n][0] // 512} 0 1 0 {self.io[n][1] // 512} 0 0 0 0\n" for i, n in enumerate(["nvme0n1p2", "sda1"])))
        nfs = lambda m, r, w: f"device nas:/{m} mounted on /mnt/{m} with fstype nfs4 statvers=1.1\n\tbytes:\t0 0 0 0 {r} {w} 0 0\n"
        self.put("proc/self/mountstats", nfs("backup", 10**9, 10**9) + nfs("media", *self.io["nas"]))
        self.put("proc/7718/io", "read_bytes: %d\nwrite_bytes: %d\n" % tuple(self.io["ffmpeg"]))
        self.put("sys/class/hwmon/hwmon0/temp1_input", str(int(1000 * (44 + total * 0.32))))
        self.put("sys/class/drm/card0/device/gpu_busy_percent", str(int(gpu(t))))
        self.put("sys/class/drm/card0/device/mem_info_vram_used", str(int((4.2 + gpu(t) / 60) * GB)))
        self.put("sys/class/drm/card0/device/hwmon/hwmon1/temp1_input", str(int(1000 * (46 + gpu(t) / 5))))
        for p in PROCS:
            pid, ppid, name, _, _, threads, mib, _, _ = p
            self.ticks[pid] += int(share(p, t) / 100 * CORES * dt * TICK)
            start = int((UPTIME - 754 if pid > 7000 else 40 + pid / 50) * TICK)
            state = "R" if share(p, t) > 5 else "S"
            self.put(f"proc/{pid}/stat", f"{pid} ({name}) {state} {ppid} 0 0 0 0 0 0 0 0 0 {self.ticks[pid]} 0 0 0 20 0 {threads} 0 {start} 0 {mib * 256}\n")

    def run(self):
        while not self.stop:
            self.update()
            time.sleep(0.01)


def shoot(work, shim, name, lang, size, keys, cfg):
    """Run rbtop in a pseudo terminal, press the keys, return the screen."""
    import pyte
    cols, rows = size
    base = Path(tempfile.mkdtemp(dir=work))
    demo = Demo(base)
    home = base / "home"
    (home / ".config/rbtop").mkdir(parents=True)
    conf = {"language": lang, "update_ms": 100, "color_mode": "truecolor", **cfg}
    shutil.copytree(ROOT / "themes", home / ".config/rbtop/themes")
    (home / ".config/rbtop/rbtop.cfg").write_text("".join(f'{k}="{v}"\n' for k, v in conf.items()))
    binary = ROOT / "target/release/rbtop"
    script = f"""set -e
mkdir -p /var/lib/docker/containers
mount --bind {base}/docker /var/lib/docker/containers
mount --bind {base}/etc/passwd /etc/passwd
mount --bind {base}/sys /sys
mount --bind {base}/proc /proc
exec env -i HOME={home} TERM=xterm-256color PATH=/nowhere LANG=C.UTF-8 TZ=UTC LD_PRELOAD={shim} {binary}"""
    pid, fd = pty.fork()
    if pid == 0:
        fcntl.ioctl(0, termios.TIOCSWINSZ, struct.pack("HHHH", rows, cols, 0, 0))
        os.execvp("unshare", ["unshare", "-m", "--propagation", "private", "sh", "-c", script])
    out = b""

    def read(seconds):
        nonlocal out
        end = time.monotonic() + seconds
        while time.monotonic() < end:
            if select.select([fd], [], [], 0.05)[0]:
                try:
                    out += os.read(fd, 65536)
                except OSError:
                    sys.exit(f"{name}: rbtop ended early:\n{out.decode('utf8', 'replace')}")

    read(1.5)
    for k in keys:
        if k is SLOW:
            demo.speed = 0.05
        elif isinstance(k, (int, float)):
            read(k)
        else:
            os.write(fd, k.encode())
            read(0.12)
    body = out
    os.kill(pid, signal.SIGTERM)
    os.waitpid(pid, 0)
    os.close(fd)
    demo.stop = True
    demo.thread.join()
    # pyte does not know "faint": pass it on as italics, which rbtop does not use
    text = re.sub(r"\x1b\[0(;1)?;2(;7)?m", lambda m: "\x1b[0%s;3%sm" % (m[1] or "", m[2] or ""), body.decode("utf8", "replace"))
    screen = pyte.Screen(cols, rows)
    pyte.Stream(screen).feed(text)
    return screen


def to_png(work, chrome, screen, target, scale):
    cw, ch, pad = 9, 18, 8
    color = lambda v, default: default if v == "default" else ("#" + v if len(v) == 6 else v)
    background = color(screen.buffer[0][0].bg, "#111111")
    cells = []
    for y in range(screen.lines):
        for x in range(screen.columns):
            c = screen.buffer[y][x]
            f, b = color(c.fg, "#dddddd"), color(c.bg, background)
            if c.reverse:
                f, b = b, f
            if c.data == " " and b == background:
                continue
            style = f"left:{x * cw}px;top:{y * ch}px;color:{f};background:{b}" + (";font-weight:700" if c.bold else "")
            text = html.escape(c.data)
            cells.append(f'<b style="{style}">' + (f'<i style="opacity:.55">{text}</i>' if c.italics else text) + "</b>")
    w, h = screen.columns * cw + 2 * pad, screen.lines * ch + 2 * pad
    page = work / "page.html"
    page.write_text(f"""<!doctype html><meta charset=utf-8><style>
body{{margin:0;background:{background}}}
div{{position:absolute;left:{pad}px;top:{pad}px;font:400 15px/{ch}px 'DejaVu Sans Mono',Menlo,monospace}}
b{{position:absolute;width:{cw}px;height:{ch}px;overflow:hidden;font-weight:400}} i{{font-style:normal}}
</style><div>{''.join(cells)}</div>""")
    subprocess.run([chrome, "--headless", "--no-sandbox", "--hide-scrollbars", f"--force-device-scale-factor={scale}", f"--window-size={w},{h}",
                    f"--user-data-dir={work}/chrome", f"--screenshot={target}", page.as_uri()], check=True, stderr=subprocess.DEVNULL, timeout=60)


# At the end: from 100 ms to the usual 2000 ms, with the load standing almost
# still, so that the graphs do not jump at their right edge.
SLOW = object()
END = [SLOW, "+" * 19, 2.3]
# down to ffmpeg, open its detail view, fill the graphs, show the usual 2000 ms
DETAIL = ["f", "ffmpeg", "\r", 0.3, "\x1b[B", "\r", 0.3, "f", *["\x7f"] * 6, "\r", 13, *END]
JOBS = {
    "screenshot": ((134, 42), DETAIL, {}),
    "options": ((100, 34), [9, *END, "o", "\x1b[B" * 20, 0.5], {}),
}
THEMES = ["nord", "gruvbox_dark", "monokai", "whiteout"]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--chrome", default=next(filter(None, map(shutil.which, ["chromium", "chromium-browser", "google-chrome"])), None))
    ap.add_argument("names", nargs="*", help="screenshot, options, themes (default: all)")
    a = ap.parse_args()
    if not a.chrome:
        sys.exit("Chrome or Chromium not found, use --chrome PATH")
    from PIL import Image
    names = a.names or [*JOBS, "themes"]
    with tempfile.TemporaryDirectory() as d:
        work = Path(d)
        (work / "shim.c").write_text(SHIM)
        shim = work / "shim.so"
        subprocess.run(["gcc", "-shared", "-fPIC", f"-DTICK={TICK}", f"-DCORES={CORES}", "-o", shim, work / "shim.c", "-ldl"], check=True)

        def save(img, path):
            img.convert("RGB").save(path, optimize=True)
            print(path.relative_to(ROOT), img.size, path.stat().st_size // 1024, "KiB")

        for n in names:
            if n == "themes":
                tiles = []
                for t in THEMES:
                    s = shoot(work, shim, t, "en", (112, 34), [9, *END], {"color_theme": t})
                    to_png(work, a.chrome, s, work / "t.png", 1)
                    tiles.append(Image.open(work / "t.png").convert("RGB"))
                w, h = tiles[0].size
                img = Image.new("RGB", (2 * w + 12, 2 * h + 12), "#808080")
                for i, t in enumerate(tiles):
                    img.paste(t, ((i % 2) * (w + 12), (i // 2) * (h + 12)))
                save(img, DOCS / "screenshot-themes.png")
                continue
            size, keys, cfg = JOBS[n]
            for lang in ["en", "de"]:
                s = shoot(work, shim, n, lang, size, keys, cfg)
                to_png(work, a.chrome, s, work / "p.png", 2)
                stem = "screenshot" if n == "screenshot" else f"screenshot-{n}"
                save(Image.open(work / "p.png"), DOCS / (stem + ("" if lang == "en" else ".de") + ".png"))


main()
