# Changelog

**English** · [Deutsch](CHANGELOG.de.md)

All notable changes to rbtop. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
versions follow [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Fixed
- The name of many AMD processors ended in a stray "8-", for example "Ryzen 7 5800X 8-"
  instead of "Ryzen 7 5800X".

## [0.6.2] - 2026-12-31

Processes keep their arguments, and updates with `apt upgrade`.

### Added
- This changelog in German, `CHANGELOG.de.md`.
- A [package source for apt](https://github.com/gbomacfly/apt), the same as for
  WatchYourLAN and groovelint: on Debian, Ubuntu and Proxmox VE, `apt upgrade` now updates rbtop too.
- The page on Docker Hub has a description in English and German, written by the CI from
  `docs/docker-hub.md`.

### Fixed
- A process that rbtop first saw while it was starting could stay without its arguments,
  `[sleep]` instead of `sleep 60`, and was not found by them with the filter.

## [0.6.1] - 2026-12-29

A fix for Docker inside Proxmox containers, and automatic tests of the interface.

### Added
- The container image is on Docker Hub too: `docker run … gbomacfly/rbtop`. It is an exact
  copy of the one on ghcr.io, with the same digest.

### Changed
- The CI tests the interface on Linux and macOS: keys, mouse, dialogs, signals, resizing
  and random input in a pseudo terminal (#19).
- The CI compares the idle load with the last release: instructions and system calls per
  update, wakeups per second (#20).

### Fixed
- Proxmox: a process of a Docker container inside an LXC container shows that container
  too, `CT 101 (hostname) docker:…` instead of only `docker:…`, and is found with the
  filter `CT 101`.

## [0.6.0] - 2026-12-28

German interface, GPU load over time, text and JSON output, and colours that work in more
terminals.

### Added
- German interface: rbtop, `--help` and `--once` are German if the locale is. The option
  `language` (`auto`, `en`, `de`) sets the language. Keys, configuration file and `--json`
  stay the same (#18).
- German man page `rbtop.de.1`, installed by the `.deb`, Homebrew and `make install`, and
  shown on the documentation site (#18).
- GPU load over time: with a GPU, the lower half of the cpu graph shows its load instead of
  the mirrored cpu graph, several GPUs side by side. `gpu_graph="false"` brings the
  mirrored graph back (#16).
- `rbtop --once` prints all values once as plain text, one fact per line, for screen
  readers and logs; `rbtop --json` prints them as JSON for scripts. Both work without a
  terminal, `--procs N` limits the process list (#15).
- Option `color_mode` (`auto`, `truecolor`, `256`, `none`). With `auto`, rbtop falls back
  to 256 colours where 24-bit colour is known not to work: in Terminal.app before macOS 26
  and in GNU screen (#14).
- `NO_COLOR` is respected: no colours, the selection in reverse video, the empty part of
  meters as dots (#14).

### Fixed
- NVIDIA: the GPU line no longer disappears for a moment after changing the update
  interval.

## [0.5.0] - 2026-12-28

Container image, documentation site and signed releases. rbtop itself behaves as in 0.4.2.

### Added
- Container image `ghcr.io/gbomacfly/rbtop` for amd64 and arm64: the static release
  binary and the themes, about 1.5 MB. Built by the release CI.
- Documentation site on GitHub Pages in English and German, generated from the READMEs,
  the man page and the other documents of the repository.
- Release files and the container image come with signed build provenance:
  `gh attestation verify <file> --repo gbomacfly/rbtop` proves that a file was built by
  the CI of this repository.
- `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md` and `ACCESSIBILITY.md`; these and
  `SECURITY.md` are available in German too.
- Forms for bug reports, ideas and hardware reports, a template for pull requests.

### Changed
- Release CI: one job publishes all files after checking them, instead of five jobs
  uploading to the same release in parallel. Started by hand, the workflow builds and
  checks the files without publishing.
- CI also tests on arm64 Linux and with Rust 1.77.

### Fixed
- `cargo install --locked rbtop` and `cargo build --locked` failed with Rust 1.77, the
  oldest supported version, because `Cargo.lock` used a format that needs Rust 1.78.

## [0.4.2] - 2026-12-16

Ideas from the bashtop forks: a look through all 556 forks and the unmerged pull
requests of bashtop for what others added.

### Added
- Man page: `man rbtop` (keys, options, files), installed by the `.deb`, Homebrew and
  `make install`, and included in the release archives.
- App menu entry (`rbtop.desktop`) on Linux desktops, opens rbtop in a terminal;
  installed by the `.deb` and `make install`.
- 4 more themes by Arkagedon from a never merged bashtop pull request (#213):
  `dark_green`, `dark_orange`, `dark_red`, `dark_yellow`.

### Fixed
- Process list: a narrow Arguments column ran into the next title
  ("ArgumentsThreads:" at 120 columns). Column titles now always keep one blank,
  and the Arguments column is titled "Args:" when "Arguments:" does not fit.

## [0.4.1] - 2026-11-29

### Fixed
- The background thread of a network mount woke up every 100 ms between two
  reads to check whether it should stop. That doubled rbtop's idle CPU (0.12 %
  instead of 0.07 % of one core with one network mount); it now sleeps for the
  whole interval and is woken only to stop.

### Changed
- Benchmark repeated with 0.4.1 (README, charts, `bench/results-2026-11-29.jsonl`).

## [0.4.0] - 2026-11-29

Network mounts in the disks box.

### Added
- Network mounts in the disks box, below the local disks: NFS, SMB/CIFS, Ceph,
  GlusterFS, sshfs, rclone, s3fs, davfs on Linux; SMB, NFS, AFP, WebDAV and
  macFUSE on macOS. Each line shows the server name; NFS mounts (and SMB shares,
  where the kernel reports it) show read/write rates.
- Network mounts are read by one background thread per mount, never in the main
  loop: a server that stops answering shows as **no response** (in red, with the
  last known size) once a request has been pending for 3 s, so within roughly the
  update interval plus 3 s; rbtop itself never hangs, and quitting works
  at once. Option `show_net_disks` (default on) hides them.
- `SECURITY.md`: how to report security problems privately.

### Changed
- crates.io releases use Trusted Publishing (OIDC, short-lived token per run)
  instead of a stored API token.
- Dependabot keeps the pinned GitHub Actions and the `libc` crate up to date.
- CI: actions/checkout 7.0.1 and action-gh-release 3.0.4 (Node 24); checkout no
  longer stores git credentials in the workspace (`persist-credentials: false`).

## [0.3.4] - 2026-11-28

Packaging: Homebrew, Debian packages and crates.io.

### Added
- Homebrew tap: `brew install gbomacfly/tap/rbtop` (prebuilt binaries for macOS
  and Linux, the release CI updates the formula for every tag).
- `.deb` packages for amd64 and arm64 (static musl build) on every release.
- crates.io: `cargo install rbtop`, and `cargo binstall rbtop` for the prebuilt
  release binaries.
- Themes are also found in `<prefix>/share/rbtop/themes` next to the binary's
  `bin/` directory (Homebrew Cellar, Linuxbrew, any `make install` PREFIX).

### Fixed
- Typing into the process filter puts the selection on the first row of the
  filtered list explicitly; before, it relied on the old top process staying
  on top, which an update tick between two key presses could change.

## [0.3.3] - 2026-11-28

Second half of the code audit: the low-priority findings and clean-ups.

### Fixed
- Kill dialog: a process that exited (or whose pid was reused by a new
  process) between opening the dialog and confirming it is no longer
  signalled; the dialog says "Process is gone" instead. Checked by start time.
- "+Tree" can no longer loop forever on a racy parent/child cycle, and collects
  the tree in one pass instead of one scan of all processes per child.
- Clicking a button while typing a filter no longer appends the button's
  letter to the filter; the filter input ends and the button acts.
- The battery tag no longer overlaps the clock on narrow terminals (80 columns):
  its meter shrinks or goes, and the tag is left out before it would overlap.
- Combining marks and other zero-width characters no longer shift process rows.
  Decomposed Latin letters (macOS keeps names in NFD) are composed, "U" + "¨"
  shows as "Ü".
- Linux: on systems with two CPU sockets the per-core temperatures of the second
  socket showed the first socket's values (core ids repeat per socket).
- The config is written to a temporary file and renamed, so it can no longer be
  left truncated. Values may contain `"` now.
- macOS: a USB disk plugged in under the diskN of a previously removed one shows
  disk io again.
- nvidia-smi is restarted with the new interval when the update time changes.
- macOS: the HID temperature fallback averages the sensors like the SMC path.
- `--help` names the right place of the `-d` timings.

### Changed
- CI: every release archive comes with a `.sha256` file, GitHub Actions are
  pinned to commit hashes, cross is pinned to 0.2.5, and a separate clippy job
  (`-D warnings`, Linux and macOS) runs on every push.
- Minimum Rust version declared in Cargo.toml (`rust-version = "1.77"`).
- No more clippy warnings.

## [0.3.2] - 2026-11-28

Security and robustness fixes from a full code audit.

### Security
- Linux: a process whose name is not valid UTF-8 (set with `prctl(PR_SET_NAME)`)
  was missing from the process list entirely, so a process could hide itself.
  Names are now parsed as bytes and shown with `�` for invalid bytes.
- pid 0 and pid 1 are never signalled, also not via "+Tree". On macOS
  `kernel_task` is pid 0 and `kill(0, …)` would hit rbtop's own process group;
  signalling init/systemd/launchd takes the whole system down.
- C1 control characters (e.g. U+009B, a one-byte CSI on some terminals), bidi
  overrides and zero-width characters in process names and command lines are
  replaced before they reach the terminal.

### Fixed
- Escape sequences split across reads (slow ssh links) no longer turn into
  Esc plus stray characters: an arrow key could open the menu, a mouse click
  could type `;15M` into the filter. A lone Esc counts as Esc after 50 ms.
- The process selection follows its pid when the list is re-sorted, instead of
  staying on the same row (and silently pointing at another process).
- nvidia-smi is started with default signal handling, so it exits together with
  rbtop (it inherited Rust's ignored SIGPIPE and could keep running). Quitting
  no longer hangs on a stuck nvidia-smi (SIGKILL after 500 ms).
- `sudo rbtop` with the user's HOME (the macOS default) no longer leaves a
  root-owned `~/.config/rbtop` behind that later normal runs cannot write.
  An existing one has to be fixed once with `sudo chown -R "$USER" ~/.config/rbtop`.
- Linux: USB drives mounted by udisks under `/run/media/<user>/` are shown again.
- Linux: pause/resume works for processes with non-UTF-8 names.

### Documentation
- README in English, German version in `README.de.md`.
- Benchmark rbtop vs. bashtop with chart, scripts and raw data (`bench/`).

## [0.3.1] - 2026-11-27

### Fixed
- macOS: no phantom "BAT 0%" on desktop Macs (Mac mini, Studio), which publish
  a battery service with `BatteryInstalled = No`.
- macOS: only an evenly spread subset of at most 6 cpu / 3 gpu SMC temperature
  sensors is read per tick; collecting took ~17 ms per tick on an M4 before.

## [0.3.0] - 2026-11-27

### Added
- macOS: cpu and gpu temperatures from the SMC (Apple Silicon and Intel), with
  the IOHID sensors as fallback.
- macOS: disk io rates per volume (APFS volumes are mapped to their physical disk).
- macOS: gpu load from IOAccelerator.
- macOS: battery status.

## [0.2.1] - 2026-11-27

### Fixed
- The Arguments column split the command line at the first space, so
  `/Applications/Google Chrome.app/…` showed `Chrome.app/…` as arguments.
  Program and arguments are now split at argv[0] (Linux and macOS).
- macOS: `/System/Volumes/Data` is no longer listed; it only repeated the root line.

## [0.2.0] - 2026-11-27

### Added
- macOS port: same UI, keys and config. Cpu, memory (Activity Monitor
  definitions), swap, disks, network and processes via native APIs.
- Release binaries for macOS: aarch64, x86_64 and universal.

### Changed
- Input waits with `select()` instead of `poll()` (macOS `poll()` does not support ttys).
- User names via `getpwuid_r`, so LDAP/sssd users are resolved on Linux too.
- `make install` works with BSD install (no `install -D`).

## [0.1.3] - 2026-11-26

### Added
- The sorted column header is highlighted, with ▲/▼ for the direction.

### Changed
- Generic virtual CPU models are shortened: "QEMU vCPU", "KVM vCPU".

## [0.1.2] - 2026-11-26

### Changed
- Readable disk names: OpenMediaVault's `/srv/dev-disk-by-label-X` shows as `X`,
  `dev-disk-by-uuid-…` as `uuid-<8 chars>`; names may use up to 20 columns.
- A device mounted several times (bind mounts) is listed once, under the nicest mountpoint.
- The `-d` timings moved to the cpu box border instead of covering a process row.

## [0.1.1] - 2026-11-26

### Added
- Click a process column header to sort by it, click again to reverse.

## [0.1.0] - 2026-11-25

### Added
- First release: bashtop rewritten in Rust with the same layout, key bindings,
  config and theme format, plus the feasible feature requests from the bashtop
  issue tracker (#17, #26/#221, #48, #63, #73, #97, #119, #185, #199).

[0.6.2]: https://github.com/gbomacfly/rbtop/compare/v0.6.1...v0.6.2
[0.6.1]: https://github.com/gbomacfly/rbtop/compare/v0.6.0...v0.6.1
[0.6.0]: https://github.com/gbomacfly/rbtop/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/gbomacfly/rbtop/compare/v0.4.2...v0.5.0
[0.4.2]: https://github.com/gbomacfly/rbtop/compare/v0.4.1...v0.4.2
[0.4.1]: https://github.com/gbomacfly/rbtop/compare/v0.4.0...v0.4.1
[0.4.0]: https://github.com/gbomacfly/rbtop/compare/v0.3.4...v0.4.0
[0.3.4]: https://github.com/gbomacfly/rbtop/compare/v0.3.3...v0.3.4
[0.3.3]: https://github.com/gbomacfly/rbtop/compare/v0.3.2...v0.3.3
[0.3.2]: https://github.com/gbomacfly/rbtop/compare/v0.3.1...v0.3.2
[0.3.1]: https://github.com/gbomacfly/rbtop/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/gbomacfly/rbtop/compare/v0.2.1...v0.3.0
[0.2.1]: https://github.com/gbomacfly/rbtop/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/gbomacfly/rbtop/compare/v0.1.3...v0.2.0
[0.1.3]: https://github.com/gbomacfly/rbtop/compare/v0.1.2...v0.1.3
[0.1.2]: https://github.com/gbomacfly/rbtop/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/gbomacfly/rbtop/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/gbomacfly/rbtop/releases/tag/v0.1.0
