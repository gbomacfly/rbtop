# rbtop – bashtop in Rust

[![CI](https://github.com/gbomacfly/rbtop/actions/workflows/ci.yml/badge.svg)](https://github.com/gbomacfly/rbtop/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/gbomacfly/rbtop)](https://github.com/gbomacfly/rbtop/releases)
[![crates.io](https://img.shields.io/crates/v/rbtop.svg)](https://crates.io/crates/rbtop)
[![Docs](https://img.shields.io/badge/docs-GitHub%20Pages-blue.svg)](https://gbomacfly.github.io/rbtop/)
[![Docker](https://img.shields.io/badge/ghcr.io-rbtop-blue.svg?logo=docker&logoColor=white)](https://github.com/gbomacfly/rbtop/pkgs/container/rbtop)
[![Docker Hub](https://img.shields.io/badge/Docker%20Hub-gbomacfly%2Frbtop-blue.svg?logo=docker&logoColor=white)](https://hub.docker.com/r/gbomacfly/rbtop)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)

**English** · [Deutsch](README.de.md)

A rewrite of [bashtop](https://github.com/aristocratos/bashtop) (aristocratos) in Rust:
same layout, **same key bindings**, same config and theme format, at a fraction of the
CPU cost. On top of that come the feasible feature requests from the original's GitHub
issues.

> [!WARNING]
> **Fully "vibe-coded".** All code, tests and this README were written by an AI
> (Claude, Anthropic). It was built and tested automatically in a sandbox and then on
> real systems, but **no human has reviewed the code line by line**. rbtop usually runs
> as root and can send signals to any process (`t`/`k`/`i`/`p`), so use it with
> appropriate care. Use at your own risk, see [LICENSE](LICENSE). Bug reports and
> reviews are welcome as issues; security problems please privately, see
> [SECURITY.md](SECURITY.md).

![rbtop: CPU and GPU graphs, memory, disks with network drives, network, and processes with the details of ffmpeg in the container jellyfin](docs/screenshot.png)

Dependencies: only the `libc` crate. No TUI framework, no psutil, no external programs
per tick.

## Installation

**Homebrew** (macOS and Linux, prebuilt):

```sh
brew install gbomacfly/tap/rbtop
brew upgrade rbtop                # later updates
```

**Debian, Ubuntu, Proxmox VE** (`.deb` with the static build, amd64 and arm64):

```sh
sudo install -d -m 755 /etc/apt/keyrings
sudo curl -fsSLo /etc/apt/keyrings/gbomacfly.asc https://gbomacfly.github.io/apt/gbomacfly.asc
sudo curl -fsSLo /etc/apt/sources.list.d/gbomacfly.sources https://gbomacfly.github.io/apt/gbomacfly.sources
sudo apt update && sudo apt install rbtop
```

Updates then come with `apt upgrade`. The [package source](https://github.com/gbomacfly/apt) is the same as for
[WatchYourLAN](https://github.com/gbomacfly/WatchYourLAN) and
[groovelint](https://github.com/gbomacfly/groovelint): if you have it already, the last line is enough.
Without it, install the `.deb` from the [releases](https://github.com/gbomacfly/rbtop/releases).

The package installs `/usr/bin/rbtop`, the
themes to `/usr/share/rbtop/themes`, the man page (`man rbtop`) and an entry in the app
menu of Linux desktops that opens rbtop in a terminal. It has no dependencies, so it also
works on older releases.

**Cargo** (builds from source, Rust ≥ 1.77):

```sh
cargo install --locked rbtop
```

With [cargo-binstall](https://github.com/cargo-bins/cargo-binstall) installed,
`cargo binstall rbtop` fetches the prebuilt binary from the releases page instead,
without compiling.

**Docker** (Linux hosts, amd64 and arm64, since 0.5.0):

```sh
docker run --rm -it --pid=host --network=host -e LANG \
  -v /:/host:ro -v /etc/passwd:/etc/passwd:ro \
  -v /var/lib/docker/containers:/var/lib/docker/containers:ro \
  -v rbtop-config:/root/.config/rbtop \
  ghcr.io/gbomacfly/rbtop
```

The same image is on [Docker Hub](https://hub.docker.com/r/gbomacfly/rbtop) as
`gbomacfly/rbtop`.

Handy to look at a host without installing anything. `--pid=host` shows the processes of
the host instead of only rbtop itself, `--network=host` its network devices. The mounts
provide, in this order, disks, user names, Docker container names, and keep the
settings; each of them is optional. `-e LANG` passes on the language. The host's root
directory is called `host` in the disks box. Signals reach host processes this way too;
hosts with AppArmor may additionally need `--security-opt apparmor=unconfined`. On macOS
Docker only shows its Linux VM, use Homebrew there.

**Release archives** for every `v*` tag on the [releases page](https://github.com/gbomacfly/rbtop/releases):

- Linux: x86_64 and aarch64, each with glibc and statically linked with musl
- macOS: `aarch64-apple-darwin` (Apple Silicon), `x86_64-apple-darwin` (Intel) and
  `universal-apple-darwin` (both in one file)

Every archive and `.deb` comes with a `.sha256` file to check the download, e.g.:

```sh
shasum -a 256 -c rbtop-v*-x86_64-unknown-linux-musl.tar.gz.sha256
```

Since 0.5.0 the releases also carry signed build provenance. With the
[GitHub CLI](https://cli.github.com) you can check that a file really was built by the CI
of this repository (the checksum alone only detects a broken download):

```sh
gh attestation verify rbtop-v*-x86_64-unknown-linux-musl.tar.gz --repo gbomacfly/rbtop
gh attestation verify oci://ghcr.io/gbomacfly/rbtop:latest --repo gbomacfly/rbtop
```

## Speed

Benchmark from 2026-11-29: rbtop 0.4.1 against bashtop 0.9.25, in both bashtop modes
(psutil = the default when psutil is installed; pure bash). Same conditions for all:
Linux VM with 2 vCPUs (x86_64), 160×45 terminal, 2500 ms update interval, two runs of
60 s each after 6 s of warm-up. rbtop runs with its defaults, which here includes one
network mount (an rclone mount of the VM) read in the background.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/bench-en-dark.svg">
  <img alt="Benchmark rbtop vs bashtop: CPU, memory and key latency" src="docs/bench-en-light.svg">
</picture>

**~70 processes (typical idle server):**

| | rbtop | bashtop bash | bashtop psutil |
|---|---|---|---|
| CPU (% of one core) | **0.07 %** | 8.1 % (×109) | 8.3 % (×111) |
| Memory (RSS) | **3.5 MiB** | 16.4 MiB (×5) | 34.5 MiB (×10) |
| Start to first frame | **0.11 s** | 1.09 s | 1.26 s |
| Key press to redraw (median / max) | **0.6 / 1.4 ms** | 40 / 50 ms | 36 / 55 ms |
| Helper processes started | **0/s** | 24/s | 22/s |
| Terminal output | **0.7 KiB/s** | 4.1 KiB/s | 4.1 KiB/s |

**~1070 processes:**

| | rbtop | bashtop bash | bashtop psutil |
|---|---|---|---|
| CPU (% of one core) | **0.41 %** | 10.4 % (×25) | 17.9 % (×44) |
| Memory (RSS) | **3.7 MiB** | 17.9 MiB | 37.0 MiB |
| Start to first frame | **0.15 s** | 1.20 s | 1.78 s |
| Key press to redraw (median / max) | **0.6 / 2.0 ms** | 42 / 160 ms | 46 / 273 ms |

What was measured:

- **CPU:** user plus system time of the whole process tree, including the short-lived
  helper processes bashtop starts (`ps`, `awk`, `grep` etc.).
- **Memory:** mean RSS of the process tree over the measurement window.
- **Helper processes:** new processes per second according to `/proc/stat`. rbtop starts
  none; the 0.03–0.09/s measured with it come from the VM itself.
- **Key press to redraw:** time from pressing Down to the first byte of the redraw,
  median and maximum of 15 key presses.
- **Start time:** from launch to the first complete frame. rbtop's number includes a
  deliberate 100 ms wait for the first CPU sample.

Under load bashtop's bash mode catches up, because it calls `ps` (written in C) once per
tick. rbtop's cost grows with every process, because the kernel has to generate each
`/proc/<pid>/stat` file individually. The psutil mode becomes the slowest with many
processes, because it walks all of them in Python.

The measurement can be repeated with [`bench/bench.py`](bench/bench.py); the raw data is
in [`bench/results-2026-11-29.jsonl`](bench/results-2026-11-29.jsonl).

```sh
python3 bench/bench.py rbtop 60 -- ./target/release/rbtop
python3 bench/bench.py bashtop 60 -- bash /path/to/bashtop
python3 bench/spawn_load.py 1000    # 1000 load processes (sleep 3600)
python3 bench/plot.py bench/results-2026-11-29.jsonl   # regenerate the chart
```

Why it is fast:

- **Diff renderer:** two cell buffers; only changed cells are written, with minimal
  cursor jumps and SGR changes, all in *one* `write()` with synchronized output
  (`?2026`).
- **Process hot path:** per tick and process only `/proc/<pid>/stat` is read, via
  `openat()` relative to an open `/proc` handle into a reused buffer. `cmdline`, UID and
  cgroup are read once per new PID (or after `exec`).
- **No polling:** `select()` sleeps until the next tick, the next second (clock) or the
  next key press; input is drawn immediately.
- **nvidia-smi**, if present, runs *once* permanently in streaming mode (`-lms`) instead
  of being started every tick.
- Release profile: LTO, `codegen-units=1`, `panic=abort`, stripped (about 700–1000 KB).

With `rbtop -d` you see the collect/draw timings live at the bottom of the CPU box.

## Keys (as in the original)

| Key | Function |
|---|---|
| Esc, M, m | Main menu |
| F2, O, o | Options |
| F1, H, h | Help |
| Ctrl-C, Q, q | Quit |
| +, A, a / -, S, s | Update timer ±100 ms |
| Up / Down (Tab) | Select in the process list |
| Enter | Detailed view of the selected process (again: close) |
| Pg Up / Pg Down | Jump one page |
| Home / End | First / last page |
| Left / Right | Previous / next sort column |
| b, B / n, N | Previous / next network device |
| E, e | Toggle tree view |
| R, r | Reverse sort order |
| F, f | Enter a filter (Enter keeps it, Esc discards it) |
| C, c | Clear the filter |
| T, t | SIGTERM to the selected process |
| K, k | SIGKILL to the selected process |
| I, i | SIGINT to the selected process |

**New** (all of these keys were unused in the original):

| Key | Function |
|---|---|
| P, p | Pause/resume: SIGSTOP or SIGCONT, depending on the current state (#185) |
| Z, z | Reset download/upload totals (#63) |
| Ctrl-Z | Suspend rbtop to the shell (`fg` brings it back) |
| Mouse | Scroll and click in the process list (clicking the selected row = details), all `┤…├` buttons are clickable |
| Mouse on column header | Sort by that column, click again to reverse (for Cpu%, lazy/responsive is kept) |

The signal dialog additionally offers **[ +Tree ]**: sends the signal to the process and
all of its descendants (requested in #185, e.g. to pause Blender render jobs).

## Feature requests from the bashtop issues

| Issue | Request | Status in rbtop |
|---|---|---|
| #17 | iotop-like I/O values | ✅ read/write rates per disk (`/proc/diskstats`, **ZFS datasets via kstat**), per process in the detailed view (`/proc/<pid>/io`) |
| #26, #221 | GPU usage | ✅ AMD via sysfs (`gpu_busy_percent`, VRAM, temperature), NVIDIA via *one* long-running `nvidia-smi` (Intel GPUs on Linux are [not supported yet](https://github.com/gbomacfly/rbtop/issues/17)); load over time in the lower half of the cpu graph (`gpu_graph="false"` for the mirrored graph of bashtop) |
| #48 | zenpower/k10temp temperatures | ✅ hwmon: coretemp (per core), k10temp (Tdie/Tctl), zenpower, cpu_thermal (ARM), acpitz/x86_pkg_temp as fallback |
| #63 | Reset network totals | ✅ key `z` |
| #73 | Graphs instead of meters for memory | ✅ option `mem_graphs` |
| #97 | Docker container info | ✅ container detected per process: Docker (incl. name), Podman, **Proxmox LXC (`CT 101 (hostname)`, also for Docker and Podman inside it) and VMs (`VM 105 (name)`)**, libvirt, k8s; the names need root; shown in the detailed view and searchable with the filter |
| #119 | zram info | ✅ zram devices with original → compressed size and ratio in the mem box |
| #185 | SIGSTOP/SIGCONT, also for child processes | ✅ key `p`, "+Tree" option |
| #199 | Battery level | ✅ in the CPU box title bar with charge/discharge symbol |
| – | Mouse support (added later in bpytop) | ✅ |
| – | Network mounts | ✅ NFS, SMB/CIFS, sshfs, rclone, Ceph, … below the local disks with the server name; NFS (and SMB) with read/write rates. Read in the background: a server that stops answering shows as **no response**, rbtop never hangs (option `show_net_disks`) |
| #230 | More themes | ✅ loads all bashtop/bpytop/btop `.theme` files unchanged; bundled are the 9 original themes and 4 more by Arkagedon from a never merged bashtop pull request (#213: `dark_green`, `dark_orange`, `dark_red`, `dark_yellow`) |
| #93 | Box with a custom command (tail -f …) | ❌ not implemented, [idea for later](https://github.com/gbomacfly/rbtop/issues/29) |
| #231 | Output to a spare VT | ❌ not needed: `openvt -s -- rbtop` |
| #235 | Windows | ❌ (Linux and macOS, see below) |

Not affected by original bug #234 (hang on `°C` in the sensors output), because rbtop
reads the hwmon values directly from `/sys` instead of parsing `sensors`.

## Build from source

Linux or macOS, Rust ≥ 1.77:

```sh
cargo build --release          # → target/release/rbtop
sudo make install              # /usr/local/bin/rbtop, themes, man page (+ app menu entry on Linux)
```

`make install PREFIX=…` works with any prefix; rbtop finds its themes in
`<prefix>/share/rbtop/themes`.

## macOS

Since 0.2.0 rbtop also runs on macOS, since 0.3.0 with temperatures, disk I/O, GPU and
battery, with the same interface, the same keys and the same config. The data comes
from the native interfaces instead of `/proc`:

| Area | Source on macOS |
|---|---|
| CPU per core, load | Mach `host_processor_info`, `getloadavg` |
| Memory, swap | `host_statistics64` (same definitions as Activity Monitor), `vm.swapusage` |
| Processes | `libproc` (`proc_pidinfo`), command line via `sysctl KERN_PROCARGS2` |
| Process I/O (detailed view) | `proc_pid_rusage` |
| Network | `sysctl NET_RT_IFLIST2` (64-bit counters) |
| Disks | `getmntinfo`: `/` as `root` plus external volumes (on APFS the Data volume shares its container with `/` and would only repeat the same numbers); network shares (SMB, NFS, AFP, WebDAV, macFUSE) below them, read with `statfs` in the background |
| Disk I/O | IOKit `IOBlockStorageDriver` statistics; APFS volumes show the rate of their physical SSD |
| CPU/GPU temperature | SMC (`Tp*`/`Te*` and `Tg*` on Apple Silicon, `TC0P` on Intel), IOHID sensors as fallback |
| GPU load | IOKit `IOAccelerator` "PerformanceStatistics" |
| Battery | IOKit `AppleSmartBattery` (MacBooks only) |

The CPU temperature is the average of the CPU sensors; per-core values don't exist on
the Mac. On Apple Silicon there is no VRAM figure, because GPU and CPU share memory.
macOS has no containers
of its own, Docker runs them in a Linux VM, so rbtop shows no container names there.

Notes:

- **`sudo rbtop`** shows CPU, memory and threads of all processes. Without root, macOS
  only reports name, user, state and start time for other users' processes; CPU and
  memory are 0 there.
- The **network device** at start is the one with the most traffic (usually `en0`);
  switch with `b`/`n` as usual or set it permanently with `net_device`.
- **Terminal:** iTerm2, Ghostty, WezTerm, kitty and Terminal.app since macOS 26 show
  24-bit colour. For an older Terminal.app rbtop switches to 256 colours by itself, see
  [Colours](#colours).
- Binaries downloaded with a **browser** are marked as "from the internet" by macOS; run
  `xattr -d com.apple.quarantine rbtop` once. Files downloaded with `curl` and the
  Homebrew install are not affected.

## Text and JSON output

`rbtop --once` measures for one second, prints the values as plain text and exits. There
are no boxes, tables or colours, one fact per line, which suits screen readers, logs and
`grep`. `rbtop --json` prints the same measurement as one line of JSON. Neither needs a
terminal, so they work over ssh, in cron jobs and in containers without `-it`.

```bash
rbtop --once                 # with the 10 processes using the most CPU
rbtop --once --procs 30      # or 30
rbtop --json | jq '.cpu.usage_percent'
rbtop --json | jq -r '.processes[] | select(.memory_percent > 5) | "\(.pid) \(.name)"'
```

- Units are part of the names: `_bytes`, `_percent`, `_bytes_per_s`, `_c`, `_s`. Unknown
  values are `null`. `cpu_percent` of a process is its share of the whole machine,
  `cpu_percent_of_core` counts one busy core as 100.
- `--json` lists all processes with their full command lines, `--procs N` limits that.
- The configuration applies here too: sorting, `proc_per_core`, `disks_filter`,
  `show_net_disks`, `check_temp`, `show_gpu`, `show_battery`, `show_swap`,
  `show_containers`, `net_device`, `custom_cpu_name`, `language`.

## Configuration

`~/.config/rbtop/rbtop.cfg`, same format as bashtop (`key="value"`). If it doesn't exist
yet, an existing `~/.config/bashtop/bashtop.cfg` is used. Everything can also be changed
in the options menu (`o`) and is saved when it is closed.

![Options menu with all settings and an explanation of the selected one](docs/screenshot-options.png)

Original options: `color_theme`, `update_ms`, `proc_sorting`, `proc_reversed`,
`proc_tree`, `check_temp`, `draw_clock`, `background_update`, `custom_cpu_name`,
`proc_gradient`, `proc_per_core`, `disks_filter` (additionally with an `exclude=`
prefix), `hires_graphs`.

New: `mem_graphs`, `show_swap`, `show_battery`, `show_gpu`, `show_containers`,
`show_net_disks`, `net_device`, `mouse`, `color_mode`, `gpu_graph`,
`language`.

### Language

The interface, `--help`, `--once` and the man page exist in English and German. With
`language="auto"` (default) rbtop is German if the locale is (`LC_ALL`, `LC_MESSAGES`,
`LANG`), otherwise English; `en` and `de` set it regardless of the locale. Keys, the
configuration file and `--json` are the same in every language. In scripts that read the
output of `--once`, set the language: `LC_ALL=C rbtop --once`.

### Themes

`color_theme` takes the themes of bashtop, bpytop and btop; 13 are included. Here are `nord`,
`gruvbox_dark`, `monokai` and `whiteout`:

![rbtop in four themes](docs/screenshot-themes.png)

Themes are looked up in `~/.config/rbtop/themes`, the theme folders of
bashtop/bpytop/btop, `/usr/{local/,}share/{rbtop,bashtop,bpytop,btop}/themes`,
`/opt/homebrew/share/{rbtop,bpytop,btop}/themes`, `themes/` next to the binary and
`<prefix>/share/rbtop/themes` for `<prefix>/bin/rbtop` (Homebrew, `.deb`, `make install`).

### Colours

`color_mode` decides which colours rbtop sends to the terminal:

| Value | Colours |
|---|---|
| `auto` (default) | 24-bit; 256 colours in GNU screen and in Terminal.app before macOS 26; none if `NO_COLOR` is set |
| `truecolor` | 24-bit |
| `256` | the nearest of the 256 palette colours |
| `none` | none: the selection is shown in reverse video, meters as `■■■··` |

A fixed value takes precedence over [`NO_COLOR`](https://no-color.org). Over ssh and with
`sudo` rbtop cannot see which terminal it runs in and uses 24-bit colour. If the colours
look wrong there, set `color_mode` to `256` in the options menu.

## Tested / not tested

Tested automatically in a real PTY, for every change on Linux and macOS: keys, mouse,
resizing down to the "Terminal size too small" message, filter, tree, detailed view,
signals including stop/continue, options, both languages, saving the config and random
input. By hand: the layout with 2–128 threads and the themes. Unit tests for the key parser
(including sequences split across reads), cgroup → container detection, theme parser,
disk names and mount filter, CPU model names, the macOS command line, splitting program
and arguments, cleaning names for display, the protection of pid 0/1, process start
times, the config round trip and SMC decoding. A full code audit (0.3.2/0.3.3) added
fuzzing of all parsers and randomized stress tests of the UI.

Checked on real systems:

- **Linux:** Debian 12 VM on Proxmox with ~1150 processes and Docker; container names
  (`docker:arr_sonarr`) are resolved correctly.
- **Proxmox VE:** names of 9 LXC containers and 3 VMs (`CT 101 (hostname)`,
  `VM 105 (name)`), as root on the host. The CPU temperature of an AMD processor
  (`k10temp`) matches the sensor.
- **macOS:** Mac mini M4: CPU, memory, processes, network, disks, disk I/O, CPU
  temperature (SMC), GPU load and temperature. That a desktop Mac shows no battery is
  checked too.
- **Network mounts:** an SMB share (`cifs`, behind a systemd automount) on a Proxmox
  host: size, usage and read/write rates match `df` and `dd`. On the Mac mini M4 the
  same share via SMB (13T, same numbers) and a WebDAV share; Time Machine's hidden
  network mount is left out. NFS 4.2 and 3 against the Linux NFS server: size, usage and
  rates match `df`, `dd` and the counters of the kernel. Hung servers were tested
  with a FUSE test filesystem that stops answering on purpose: "no response", no hang,
  quitting works.
- **Docker image:** amd64 on Linux: processes, disks, network and container names of the
  host, SIGTERM to a host process, also on Debian 12 with AppArmor (`docker-default`).
  arm64: starts in Docker on the Mac mini M4.
- **Packages:** `brew install gbomacfly/tap/rbtop` on the Mac mini M4; the `.deb` for
  amd64 (installed and removed on Debian) and arm64 (on aarch64 Linux); 0.6.2 for amd64
  from the apt package source.

**Not yet tested on real hardware:** Linux temperature sensors other than `k10temp`, GPU (AMD via sysfs,
NVIDIA via `nvidia-smi`), the battery display on laptops (Linux and MacBook) and Intel Macs.
Please report deviations as an issue.

## Contributing

Bug reports, ideas, pull requests: [CONTRIBUTING.md](CONTRIBUTING.md). The
[code of conduct](CODE_OF_CONDUCT.md) applies. What rbtop does for accessibility and what
is missing is described in [ACCESSIBILITY.md](ACCESSIBILITY.md).

## Changelog

What changed in which version: [CHANGELOG.md](CHANGELOG.md) (also shown as release notes on the [releases page](https://github.com/gbomacfly/rbtop/releases)).

## License

Apache-2.0 like the original. Themes from the bashtop repository.
