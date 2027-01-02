# rbtop – bashtop in Rust

[![CI](https://github.com/gbomacfly/rbtop/actions/workflows/ci.yml/badge.svg)](https://github.com/gbomacfly/rbtop/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/gbomacfly/rbtop)](https://github.com/gbomacfly/rbtop/releases)
[![crates.io](https://img.shields.io/crates/v/rbtop.svg)](https://crates.io/crates/rbtop)
[![Docs](https://img.shields.io/badge/docs-GitHub%20Pages-blue.svg)](https://gbomacfly.github.io/rbtop/de/)
[![Docker](https://img.shields.io/badge/ghcr.io-rbtop-blue.svg?logo=docker&logoColor=white)](https://github.com/gbomacfly/rbtop/pkgs/container/rbtop)
[![Docker Hub](https://img.shields.io/badge/Docker%20Hub-gbomacfly%2Frbtop-blue.svg?logo=docker&logoColor=white)](https://hub.docker.com/r/gbomacfly/rbtop)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)

[English](README.md) · **Deutsch**

Ein Nachbau von [bashtop](https://github.com/aristocratos/bashtop) (aristocratos) in Rust:
gleiches Layout, **gleiche Tastenbelegung**, gleiches Config- und Theme-Format, aber ein
Bruchteil der CPU-Last. Dazu kommen die umsetzbaren Feature-Requests aus den GitHub-Issues
des Originals.

> [!WARNING]
> **Komplett „vibe-gecoded“.** Der gesamte Code, die Tests und diese README wurden von
> einer KI (Claude, Anthropic) geschrieben. Gebaut und getestet wurde automatisiert in
> einer Sandbox und anschließend auf echten Systemen, aber **kein Mensch hat den Code
> Zeile für Zeile reviewt**. rbtop läuft meist als root und kann Signale an beliebige
> Prozesse schicken (`t`/`k`/`i`/`p`), also mit entsprechender Vorsicht benutzen.
> Benutzung auf eigene Gefahr, siehe [LICENSE](LICENSE). Bugs und Reviews sind als Issue
> willkommen, Sicherheitslücken bitte vertraulich, siehe [SECURITY.de.md](SECURITY.de.md).

![rbtop: Verlauf von CPU und GPU, Speicher, Laufwerke mit Netzlaufwerken, Netzwerk und Prozesse mit den Details von ffmpeg im Container jellyfin](docs/screenshot.de.png)

Abhängigkeiten: nur das `libc`-Crate. Kein TUI-Framework, kein psutil, keine
externen Programme pro Tick.

## Installation

**Homebrew** (macOS und Linux, fertig gebaut):

```sh
brew install gbomacfly/tap/rbtop
brew upgrade rbtop                # spätere Updates
```

**Debian, Ubuntu, Proxmox VE** (`.deb` mit dem statischen Build, amd64 und arm64):

```sh
sudo install -d -m 755 /etc/apt/keyrings
sudo curl -fsSLo /etc/apt/keyrings/gbomacfly.asc https://gbomacfly.github.io/apt/gbomacfly.asc
sudo curl -fsSLo /etc/apt/sources.list.d/gbomacfly.sources https://gbomacfly.github.io/apt/gbomacfly.sources
sudo apt update && sudo apt install rbtop
```

Updates kommen danach mit `apt upgrade`. Die [Paketquelle](https://github.com/gbomacfly/apt) ist dieselbe wie für
[WatchYourLAN](https://github.com/gbomacfly/WatchYourLAN) und
[groovelint](https://github.com/gbomacfly/groovelint): Hast du sie schon, reicht die letzte Zeile.
Ohne sie installierst du das `.deb` aus den [Releases](https://github.com/gbomacfly/rbtop/releases).

Das Paket installiert `/usr/bin/rbtop`, die
Themes nach `/usr/share/rbtop/themes`, die Man-Page (`man rbtop`) und einen Eintrag im
Anwendungsmenü von Linux-Desktops, der rbtop in einem Terminal öffnet. Es hat keine
Abhängigkeiten und läuft deshalb auch auf älteren Releases.

**Cargo** (baut aus dem Quellcode, Rust ≥ 1.77):

```sh
cargo install --locked rbtop
```

Wer [cargo-binstall](https://github.com/cargo-bins/cargo-binstall) installiert hat,
bekommt mit `cargo binstall rbtop` stattdessen das fertige Binary von der
Release-Seite, ohne Kompilieren.

**Docker** (Linux-Hosts, amd64 und arm64, seit 0.5.0):

```sh
docker run --rm -it --pid=host --network=host -e LANG \
  -v /:/host:ro -v /etc/passwd:/etc/passwd:ro \
  -v /var/lib/docker/containers:/var/lib/docker/containers:ro \
  -v rbtop-config:/root/.config/rbtop \
  ghcr.io/gbomacfly/rbtop
```

Dasselbe Image liegt auf [Docker Hub](https://hub.docker.com/r/gbomacfly/rbtop) als
`gbomacfly/rbtop`.

Praktisch, um einen Host anzusehen, ohne etwas zu installieren. `--pid=host` zeigt die
Prozesse des Hosts statt nur rbtop selbst, `--network=host` seine Netzwerkgeräte. Die
Mounts liefern der Reihe nach Disks, Benutzernamen, Docker-Container-Namen und behalten
die Einstellungen; jeder davon darf fehlen. `-e LANG` gibt die Sprache weiter. Das
Wurzelverzeichnis des Hosts heißt in der Disk-Box `host`. Signale erreichen damit auch
Host-Prozesse, auf Hosts mit AppArmor braucht das unter Umständen zusätzlich
`--security-opt apparmor=unconfined`. Unter macOS zeigt Docker nur seine Linux-VM, nimm
dort Homebrew.

**Release-Archive** zu jedem Tag `v*` auf der [Release-Seite](https://github.com/gbomacfly/rbtop/releases):

- Linux: x86_64 und aarch64, jeweils glibc und statisch mit musl
- macOS: `aarch64-apple-darwin` (Apple Silicon), `x86_64-apple-darwin` (Intel) und
  `universal-apple-darwin` (beides in einer Datei)

Zu jedem Archiv und `.deb` gibt es eine `.sha256`-Datei, damit lässt sich der Download
prüfen, z. B.:

```sh
shasum -a 256 -c rbtop-v*-x86_64-unknown-linux-musl.tar.gz.sha256
```

Seit 0.5.0 haben die Releases zusätzlich einen signierten Herkunftsnachweis. Mit der
[GitHub CLI](https://cli.github.com) lässt sich prüfen, dass eine Datei wirklich aus der
CI dieses Repositorys stammt (die Prüfsumme allein erkennt nur einen kaputten Download):

```sh
gh attestation verify rbtop-v*-x86_64-unknown-linux-musl.tar.gz --repo gbomacfly/rbtop
gh attestation verify oci://ghcr.io/gbomacfly/rbtop:latest --repo gbomacfly/rbtop
```

## Speed

Benchmark vom 29.11.2026: rbtop 0.4.1 gegen bashtop 0.9.25, beide bashtop-Modi
(psutil = Standard, wenn psutil installiert ist; reines Bash). Gleiche Bedingungen
für alle: Linux-VM mit 2 vCPUs (x86_64), Terminal 160×45, Takt 2500 ms, je zwei
Läufe à 60 s nach 6 s Einschwingzeit. rbtop läuft mit seinen Standardeinstellungen,
hier also mit einem im Hintergrund abgefragten Netzlaufwerk (ein rclone-Mount der VM).

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/bench-de-dark.svg">
  <img alt="Benchmark rbtop vs. bashtop: CPU, Speicher und Reaktionszeit" src="docs/bench-de-light.svg">
</picture>

**~70 Prozesse (normaler Server-Leerlauf):**

| | rbtop | bashtop Bash | bashtop psutil |
|---|---|---|---|
| CPU (% eines Kerns) | **0,07 %** | 8,1 % (×109) | 8,3 % (×111) |
| Speicher (RSS) | **3,5 MiB** | 16,4 MiB (×5) | 34,5 MiB (×10) |
| Start bis erstes Bild | **0,11 s** | 1,09 s | 1,26 s |
| Reaktion auf Taste (Median / max) | **0,6 / 1,4 ms** | 40 / 50 ms | 36 / 55 ms |
| Gestartete Hilfsprozesse | **0/s** | 24/s | 22/s |
| Terminal-Ausgabe | **0,7 KiB/s** | 4,1 KiB/s | 4,1 KiB/s |

**~1070 Prozesse:**

| | rbtop | bashtop Bash | bashtop psutil |
|---|---|---|---|
| CPU (% eines Kerns) | **0,41 %** | 10,4 % (×25) | 17,9 % (×44) |
| Speicher (RSS) | **3,7 MiB** | 17,9 MiB | 37,0 MiB |
| Start bis erstes Bild | **0,15 s** | 1,20 s | 1,78 s |
| Reaktion auf Taste (Median / max) | **0,6 / 2,0 ms** | 42 / 160 ms | 46 / 273 ms |

Gemessen wurde:

- **CPU:** User- plus System-Zeit des ganzen Prozessbaums, einschließlich der
  kurzlebigen Hilfsprozesse, die bashtop startet (`ps`, `awk`, `grep` usw.).
- **Speicher:** mittlerer RSS-Wert des Prozessbaums über die Messdauer.
- **Hilfsprozesse:** neue Prozesse pro Sekunde laut `/proc/stat`. rbtop startet keine;
  die dabei gemessenen 0,03–0,09/s stammen von der VM selbst.
- **Reaktion auf Taste:** Zeit vom Druck auf Pfeil runter bis zum ersten neu
  gezeichneten Byte, Median und Maximum aus 15 Tastendrücken.
- **Startzeit:** vom Programmstart bis zum ersten vollständigen Bild. Bei rbtop sind
  darin absichtlich 100 ms für die erste CPU-Messung enthalten.

Unter Last holt bashtops Bash-Modus auf, weil er pro Tick einmal das in C geschriebene
`ps` aufruft. Bei rbtop steigen die Kosten mit jedem Prozess, weil der Kernel jede
`/proc/<pid>/stat`-Datei einzeln erzeugen muss. Der psutil-Modus wird bei vielen
Prozessen am langsamsten, weil er alle Prozesse in Python durchläuft.

Die Messung lässt sich mit [`bench/bench.py`](bench/bench.py) wiederholen; die
Rohdaten liegen in [`bench/results-2026-11-29.jsonl`](bench/results-2026-11-29.jsonl).

```sh
python3 bench/bench.py rbtop 60 -- ./target/release/rbtop
python3 bench/bench.py bashtop 60 -- bash /pfad/zu/bashtop
python3 bench/spawn_load.py 1000    # 1000 Last-Prozesse (sleep 3600)
python3 bench/plot.py bench/results-2026-11-29.jsonl   # Grafik neu erzeugen
```

Warum es so schnell ist:

- **Diff-Renderer:** zwei Zellpuffer; geschrieben werden nur geänderte Zellen, mit
  minimalen Cursor-Sprüngen und SGR-Wechseln, alles in *einem* `write()` mit Synchronized
  Output (`?2026`).
- **Prozess-Hot-Path:** pro Tick wird pro Prozess nur `/proc/<pid>/stat` gelesen, via
  `openat()` relativ zu einem offenen `/proc`-Handle in einen wiederverwendeten Puffer.
  `cmdline`, UID und cgroup werden nur einmal pro neuer PID gelesen (bzw. nach `exec`).
- **Kein Polling:** `select()` schläft bis zum nächsten Tick, zur nächsten Sekunde (Uhr)
  oder bis zum nächsten Tastendruck; Eingaben werden sofort gezeichnet.
- **nvidia-smi** läuft, wenn vorhanden, *einmal* dauerhaft im Streaming-Modus (`-lms`),
  statt jeden Tick neu gestartet zu werden.
- Release-Profil: LTO, `codegen-units=1`, `panic=abort`, gestrippt (ca. 700–1000 KB).

Mit `rbtop -d` siehst du die Zeiten für Sammeln/Zeichnen live am unteren Rand der CPU-Box.

## Tasten (wie im Original)

| Taste | Funktion |
|---|---|
| Esc, M, m | Hauptmenü |
| F2, O, o | Optionen |
| F1, H, h | Hilfe |
| Ctrl-C, Q, q | Beenden |
| +, A, a / -, S, s | Update-Timer ±100 ms |
| Up / Down (Tab) | Auswahl in der Prozessliste |
| Enter | Detailansicht des ausgewählten Prozesses (nochmal: schließen) |
| Pg Up / Pg Down | Eine Seite springen |
| Home / End | Erste / letzte Seite |
| Left / Right | Vorherige / nächste Sortierung |
| b, B / n, N | Vorheriges / nächstes Netzwerkgerät |
| E, e | Baumansicht umschalten |
| R, r | Sortierung umkehren |
| F, f | Filter eingeben (Enter übernimmt, Esc verwirft) |
| C, c | Filter löschen |
| T, t | SIGTERM an ausgewählten Prozess |
| K, k | SIGKILL an ausgewählten Prozess |
| I, i | SIGINT an ausgewählten Prozess |

**Neu** (alle Tasten waren im Original frei):

| Taste | Funktion |
|---|---|
| P, p | Pause/Fortsetzen: SIGSTOP bzw. SIGCONT, je nach aktuellem Status (#185) |
| Z, z | Download/Upload-Summen zurücksetzen (#63) |
| Ctrl-Z | rbtop in den Hintergrund (`fg` holt es zurück) |
| Maus | Scrollen und Klicken in der Prozessliste (Klick auf ausgewählte Zeile = Details), alle `┤…├`-Buttons sind klickbar |
| Maus auf Spaltenkopf | Nach dieser Spalte sortieren, erneuter Klick kehrt die Reihenfolge um (bei Cpu% bleibt ruhig/direkt erhalten) |

Im Signal-Dialog gibt es zusätzlich **[ +Baum ]**: schickt das Signal an den Prozess und
alle seine Nachfahren (Wunsch aus #185, z. B. Blender-Renderjobs pausieren).

## Feature-Requests aus den bashtop-Issues

| Issue | Wunsch | Status in rbtop |
|---|---|---|
| #17 | iotop-artige I/O-Werte | ✅ Lese-/Schreibraten pro Disk (`/proc/diskstats`, **ZFS-Datasets über kstat**), pro Prozess in der Detailansicht (`/proc/<pid>/io`) |
| #26, #221 | GPU-Auslastung | ✅ AMD über sysfs (`gpu_busy_percent`, VRAM, Temperatur), NVIDIA über *ein* dauerlaufendes `nvidia-smi` (Intel-GPUs unter Linux [noch nicht](https://github.com/gbomacfly/rbtop/issues/17)); Verlauf der Last in der unteren Hälfte des CPU-Graphen (`gpu_graph="false"` für den gespiegelten Graphen von bashtop) |
| #48 | zenpower/k10temp-Temperaturen | ✅ hwmon: coretemp (pro Kern), k10temp (Tdie/Tctl), zenpower, cpu_thermal (ARM), acpitz/x86_pkg_temp als Fallback |
| #63 | Netzwerk-Summen zurücksetzen | ✅ Taste `z` |
| #73 | Graphen statt Balken für Speicher | ✅ Option `mem_graphs` |
| #97 | Docker-Container-Infos | ✅ Container pro Prozess erkannt: Docker (inkl. Name), Podman, **Proxmox-LXC (`CT 101 (hostname)`, auch bei Docker und Podman darin) und -VMs (`VM 105 (name)`)**, libvirt, k8s; die Namen brauchen root; in der Detailansicht und im Filter suchbar |
| #119 | zram-Infos | ✅ zram-Geräte mit Original → komprimiert und Ratio in der Mem-Box |
| #185 | SIGSTOP/SIGCONT, auch für Kindprozesse | ✅ Taste `p`, Option „+Baum“ |
| #199 | Akkustand | ✅ in der CPU-Box-Titelleiste mit Lade-/Entladesymbol |
| – | Maussteuerung (in bpytop nachgereicht) | ✅ |
| – | Netzlaufwerke | ✅ NFS, SMB/CIFS, sshfs, rclone, Ceph, … unter den lokalen Disks mit Server-Namen; NFS (und SMB) mit Lese-/Schreibraten. Abfrage im Hintergrund: ein Server, der nicht mehr antwortet, erscheint als **keine Antwort**, rbtop hängt nie (Option `show_net_disks`) |
| #230 | Weitere Themes | ✅ lädt alle bashtop/bpytop/btop-`.theme`-Dateien unverändert; dabei sind die 9 Original-Themes und 4 weitere von Arkagedon aus einem nie gemergten bashtop-Pull-Request (#213: `dark_green`, `dark_orange`, `dark_red`, `dark_yellow`) |
| #93 | Box mit eigenem Kommando (tail -f …) | ❌ nicht umgesetzt, [Idee für später](https://github.com/gbomacfly/rbtop/issues/29) |
| #231 | Ausgabe auf freie VT umleiten | ❌ nicht nötig: `openvt -s -- rbtop` |
| #235 | Windows | ❌ (Linux und macOS, siehe unten) |

Nicht betroffen von Original-Bug #234 (Hänger bei `°C` in der sensors-Ausgabe), weil
rbtop die hwmon-Werte direkt aus `/sys` liest statt `sensors` zu parsen.

## Selbst bauen

Linux oder macOS, Rust ≥ 1.77:

```sh
cargo build --release          # → target/release/rbtop
sudo make install              # /usr/local/bin/rbtop, themes, man page (+ app menu entry on Linux)
```

`make install PREFIX=…` funktioniert mit jedem Prefix; rbtop findet seine Themes dann in
`<prefix>/share/rbtop/themes`.

## macOS

Seit 0.2.0 läuft rbtop auch auf macOS, seit 0.3.0 mit Temperaturen, Disk-I/O, GPU und Akku, mit derselben Oberfläche, denselben Tasten und
derselben Config. Die Daten kommen aus den nativen Schnittstellen statt aus `/proc`:

| Bereich | Quelle unter macOS |
|---|---|
| CPU pro Kern, Load | Mach `host_processor_info`, `getloadavg` |
| Speicher, Swap | `host_statistics64` (Werte wie in der Aktivitätsanzeige), `vm.swapusage` |
| Prozesse | `libproc` (`proc_pidinfo`), Kommandozeile über `sysctl KERN_PROCARGS2` |
| Prozess-I/O (Detailansicht) | `proc_pid_rusage` |
| Netzwerk | `sysctl NET_RT_IFLIST2` (64-Bit-Zähler) |
| Disks | `getmntinfo`: `/` als `root` und externe Volumes (das Data-Volume teilt sich bei APFS den Container mit `/` und würde nur dieselben Zahlen wiederholen); Netzlaufwerke (SMB, NFS, AFP, WebDAV, macFUSE) darunter, per `statfs` im Hintergrund gelesen |
| Disk-I/O | IOKit `IOBlockStorageDriver`-Statistiken; APFS-Volumes zeigen die Rate ihrer physischen SSD |
| CPU-/GPU-Temperatur | SMC (`Tp*`/`Te*` bzw. `Tg*` auf Apple Silicon, `TC0P` auf Intel), Fallback IOHID-Sensoren |
| GPU-Last | IOKit `IOAccelerator` „PerformanceStatistics“ |
| Akku | IOKit `AppleSmartBattery` (nur MacBooks) |

Die CPU-Temperatur ist der Mittelwert aller CPU-Sensoren, Werte pro Kern gibt es auf
dem Mac nicht. Bei Apple Silicon entfällt die VRAM-Angabe, weil GPU und CPU sich den
Speicher teilen. Eigene Container hat macOS nicht,
Docker führt sie in einer Linux-VM aus. rbtop zeigt dort deshalb keine Container-Namen.

Hinweise:

- **`sudo rbtop`** zeigt CPU, Speicher und Threads aller Prozesse. Ohne root liefert macOS
  für Prozesse anderer Benutzer nur Name, Benutzer, Status und Startzeit; dort stehen
  CPU und Speicher dann auf 0.
- Das **Netzwerkgerät** beim Start ist das mit dem meisten Traffic (meist `en0`);
  wechseln wie gewohnt mit `b`/`n` oder fest über `net_device`.
- **Terminal:** iTerm2, Ghostty, WezTerm, kitty und Terminal.app ab macOS 26 zeigen
  24-Bit-Farben. Bei älterem Terminal.app wechselt rbtop von selbst auf 256 Farben,
  siehe [Farben](#farben).
- Per **Browser** geladene Binaries markiert macOS als „aus dem Internet“; dann einmal
  `xattr -d com.apple.quarantine rbtop`. Mit `curl` geladene und die Homebrew-Installation
  sind nicht betroffen.

## Text- und JSON-Ausgabe

`rbtop --once` misst eine Sekunde lang, gibt die Werte als reinen Text aus und beendet
sich. Es gibt keine Rahmen, Tabellen oder Farben, nur eine Angabe pro Zeile. Das passt für
Screenreader, Logs und `grep`. `rbtop --json` gibt dieselbe Messung als eine Zeile JSON
aus. Beides braucht kein Terminal und läuft deshalb auch über ssh, in Cronjobs und in
Containern ohne `-it`.

```bash
rbtop --once                 # mit den 10 Prozessen, die am meisten CPU brauchen
rbtop --once --procs 30      # oder 30
rbtop --json | jq '.cpu.usage_percent'
rbtop --json | jq -r '.processes[] | select(.memory_percent > 5) | "\(.pid) \(.name)"'
```

- Die Einheit steht im Namen: `_bytes`, `_percent`, `_bytes_per_s`, `_c`, `_s`. Unbekannte
  Werte sind `null`. `cpu_percent` eines Prozesses ist sein Anteil am ganzen Rechner, bei
  `cpu_percent_of_core` ist ein ausgelasteter Kern 100.
- `--json` listet alle Prozesse mit ihren vollständigen Befehlszeilen, `--procs N`
  begrenzt das.
- Die Konfiguration gilt auch hier: Sortierung, `proc_per_core`, `disks_filter`,
  `show_net_disks`, `check_temp`, `show_gpu`, `show_battery`, `show_swap`,
  `show_containers`, `net_device`, `custom_cpu_name`, `language`.

## Konfiguration

`~/.config/rbtop/rbtop.cfg`, Format wie bashtop (`key="value"`). Gibt es noch keine,
wird eine vorhandene `~/.config/bashtop/bashtop.cfg` übernommen. Alles ist auch im
Optionsmenü (`o`) änderbar und wird beim Schließen gespeichert.

![Optionsmenü mit allen Einstellungen und einer Erklärung zur ausgewählten](docs/screenshot-options.de.png)

Original-Optionen: `color_theme`, `update_ms`, `proc_sorting`, `proc_reversed`,
`proc_tree`, `check_temp`, `draw_clock`, `background_update`, `custom_cpu_name`,
`proc_gradient`, `proc_per_core`, `disks_filter` (zusätzlich mit `exclude=`-Präfix),
`hires_graphs`.

Neu: `mem_graphs`, `show_swap`, `show_battery`, `show_gpu`, `show_containers`,
`show_net_disks`, `net_device`, `mouse`, `color_mode`, `gpu_graph`,
`language`.

### Sprache

Die Oberfläche, `--help`, `--once` und die Man-Page gibt es auf Englisch und Deutsch. Mit
`language="auto"` (Standard) ist rbtop deutsch, wenn die Locale es ist (`LC_ALL`,
`LC_MESSAGES`, `LANG`), sonst englisch; `en` und `de` legen die Sprache unabhängig davon
fest. Tasten, Konfigurationsdatei und `--json` sind in jeder Sprache gleich. Skripte, die
die Ausgabe von `--once` lesen, sollten die Sprache festlegen: `LC_ALL=C rbtop --once`.

### Themes

`color_theme` nimmt die Themes von bashtop, bpytop und btop, 13 sind dabei. Hier `nord`,
`gruvbox_dark`, `monokai` und `whiteout`:

![rbtop in vier Themes](docs/screenshot-themes.png)

Themes werden gesucht in `~/.config/rbtop/themes`, den Theme-Ordnern von
bashtop/bpytop/btop, `/usr/{local/,}share/{rbtop,bashtop,bpytop,btop}/themes`,
`/opt/homebrew/share/{rbtop,bpytop,btop}/themes`, `themes/` neben der Binary und
`<prefix>/share/rbtop/themes` für `<prefix>/bin/rbtop` (Homebrew, `.deb`, `make install`).

### Farben

`color_mode` legt fest, welche Farben rbtop an das Terminal schickt:

| Wert | Farben |
|---|---|
| `auto` (Standard) | 24 Bit; 256 Farben in GNU screen und in Terminal.app vor macOS 26; keine, wenn `NO_COLOR` gesetzt ist |
| `truecolor` | 24 Bit |
| `256` | die jeweils nächste der 256 Palettenfarben |
| `none` | keine: Die Auswahl erscheint invertiert, Balken als `■■■··` |

Ein fester Wert hat Vorrang vor [`NO_COLOR`](https://no-color.org). Über ssh und mit
`sudo` sieht rbtop nicht, in welchem Terminal es läuft, und nutzt 24-Bit-Farben. Sehen die
Farben dort falsch aus, stell `color_mode` im Optionsmenü auf `256`.

## Getestet / nicht getestet

Automatisch getestet in einem echten PTY, bei jeder Änderung unter Linux und macOS: Tasten,
Maus, Größenänderung bis zur Meldung „Das Terminal ist zu klein“, Filter, Baum,
Detailansicht, Signale inkl. Stop/Continue, Optionen, beide Sprachen, Config-Speicherung
und Zufallseingaben. Von Hand: das Layout mit 2–128 Threads und die Themes.
Unit-Tests für Tastatur-Parser (auch über mehrere Lesevorgänge zerteilte Sequenzen),
cgroup→Container-Erkennung, Theme-Parser, Disk-Namen und Mount-Filter,
CPU-Modellnamen, die macOS-Kommandozeilen, die Trennung von Programm und Argumenten,
die Bereinigung von Namen für die Anzeige, den Schutz von PID 0/1, Prozess-Startzeiten,
das Speichern und Laden der Config sowie die SMC-Dekodierung. Ein komplettes Code-Audit
(0.3.2/0.3.3) hat zusätzlich alle Parser gefuzzt und die Oberfläche mit zufälligen
Eingaben einem Stresstest unterzogen.

Auf echten Systemen geprüft:

- **Linux:** Debian-12-VM unter Proxmox mit ~1150 Prozessen und Docker; die
  Container-Namen (`docker:arr_sonarr`) werden korrekt aufgelöst.
- **Proxmox VE:** die Namen von 9 LXC-Containern und 3 VMs (`CT 101 (hostname)`,
  `VM 105 (name)`), als root auf dem Host. Die CPU-Temperatur eines AMD-Prozessors
  (`k10temp`) stimmt mit dem Sensor überein.
- **macOS:** Mac mini M4: CPU, Speicher, Prozesse, Netz, Disks, Disk-I/O,
  CPU-Temperatur (SMC), GPU-Last und -Temperatur. Dass ein Desktop-Mac keinen Akku
  anzeigt, ist ebenfalls geprüft.
- **Netzlaufwerke:** eine SMB-Freigabe (`cifs`, hinter einem systemd-Automount) auf
  einem Proxmox-Host: Größe, Belegung und Lese-/Schreibraten passen zu `df` und `dd`.
  Auf dem Mac mini M4 dieselbe Freigabe per SMB (13T, dieselben Zahlen) und eine
  WebDAV-Freigabe; der versteckte Netzwerk-Mount von Time Machine bleibt ausgeblendet.
  NFS 4.2 und 3 gegen den NFS-Server von Linux: Größe, Belegung und Raten passen zu `df`,
  `dd` und den Zählern des Kernels.
  Hängende Server sind mit einem FUSE-Test-Dateisystem getestet, das absichtlich nicht
  mehr antwortet: „keine Antwort“, kein Hänger, Beenden funktioniert.
- **Docker-Image:** amd64 unter Linux: Prozesse, Disks, Netz und Container-Namen des
  Hosts, SIGTERM an einen Host-Prozess, auch unter Debian 12 mit AppArmor
  (`docker-default`). arm64: startet in Docker auf dem Mac mini M4.
- **Pakete:** `brew install gbomacfly/tap/rbtop` auf dem Mac mini M4; das `.deb` für
  amd64 (unter Debian installiert und wieder entfernt) und arm64 (auf aarch64-Linux);
  0.6.2 für amd64 aus der apt-Paketquelle.

**Noch nicht auf echter Hardware getestet:** Linux-Temperatursensoren außer `k10temp`, GPU (AMD
über sysfs, NVIDIA über `nvidia-smi`), die Akku-Anzeige auf Laptops (Linux und MacBook) und
Intel-Macs. Abweichungen bitte als Issue melden.

## Mitmachen

Fehler melden, Ideen, Pull Requests: [CONTRIBUTING.de.md](CONTRIBUTING.de.md). Es gilt der
[Verhaltenskodex](CODE_OF_CONDUCT.de.md). Was rbtop für Barrierefreiheit tut und was fehlt,
steht in [ACCESSIBILITY.de.md](ACCESSIBILITY.de.md).

## Changelog

Was sich in welcher Version geändert hat: [CHANGELOG.de.md](CHANGELOG.de.md) (auf Englisch auch als Release-Notes auf der [Release-Seite](https://github.com/gbomacfly/rbtop/releases)).

## Lizenz

Apache-2.0 wie das Original. Themes aus dem bashtop-Repository.
