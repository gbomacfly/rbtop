# Changelog

[English](CHANGELOG.md) · **Deutsch**

Alle nennenswerten Änderungen an rbtop. Das Format folgt [Keep a Changelog](https://keepachangelog.com/de/1.1.0/), die
Versionen folgen [Semantic Versioning](https://semver.org/lang/de/).

## [Unreleased]

### Behoben
- Der Name vieler AMD-Prozessoren endete mit einem überflüssigen „8-“, zum Beispiel
  „Ryzen 7 5800X 8-“ statt „Ryzen 7 5800X“.

## [0.6.2] - 2026-12-31

Prozesse behalten ihre Argumente, und Updates kommen per `apt upgrade`.

### Neu
- Dieses Changelog auf Deutsch, `CHANGELOG.de.md`.
- Eine [Paketquelle für apt](https://github.com/gbomacfly/apt), dieselbe wie für
  WatchYourLAN und groovelint: Unter Debian, Ubuntu und Proxmox VE aktualisiert `apt upgrade` jetzt auch rbtop.
- Die Seite auf Docker Hub hat eine Beschreibung auf Englisch und Deutsch, geschrieben von
  der CI aus `docs/docker-hub.md`.

### Behoben
- Ein Prozess, den rbtop zum ersten Mal beim Starten sah, konnte ohne seine Argumente
  bleiben, `[sleep]` statt `sleep 60`, und wurde über sie mit dem Filter nicht gefunden.

## [0.6.1] - 2026-12-29

Eine Korrektur für Docker in Proxmox-Containern und automatische Tests der Oberfläche.

### Neu
- Das Container-Image gibt es auch auf Docker Hub: `docker run … gbomacfly/rbtop`. Es ist
  eine exakte Kopie des Images auf ghcr.io, mit demselben Digest.

### Geändert
- Die CI testet die Oberfläche unter Linux und macOS: Tasten, Maus, Dialoge, Signale,
  Größenänderungen und zufällige Eingaben in einem Pseudo-Terminal (#19).
- Die CI vergleicht die Last im Leerlauf mit dem letzten Release: Befehle und
  Systemaufrufe pro Aktualisierung, Aufwachvorgänge pro Sekunde (#20).

### Behoben
- Proxmox: Ein Prozess aus einem Docker-Container in einem LXC-Container zeigt auch diesen
  Container an, `CT 101 (hostname) docker:…` statt nur `docker:…`, und wird mit dem
  Filter `CT 101` gefunden.

## [0.6.0] - 2026-12-28

Deutsche Oberfläche, GPU-Last im Verlauf, Text- und JSON-Ausgabe und Farben, die in mehr
Terminals funktionieren.

### Neu
- Deutsche Oberfläche: rbtop, `--help` und `--once` sind deutsch, wenn die Locale es ist.
  Die Option `language` (`auto`, `en`, `de`) legt die Sprache fest. Tasten,
  Konfigurationsdatei und `--json` bleiben gleich (#18).
- Deutsche Man-Page `rbtop.de.1`, installiert vom `.deb`, von Homebrew und von
  `make install`, und auf der Doku-Seite zu sehen (#18).
- GPU-Last im Verlauf: Mit einer GPU zeigt die untere Hälfte des CPU-Graphen deren Last
  statt des gespiegelten CPU-Graphen, mehrere GPUs nebeneinander. `gpu_graph="false"`
  bringt den gespiegelten Graphen zurück (#16).
- `rbtop --once` gibt alle Werte einmal als reinen Text aus, eine Angabe pro Zeile, für
  Screenreader und Logs; `rbtop --json` gibt sie als JSON für Skripte aus. Beide
  funktionieren ohne Terminal, `--procs N` begrenzt die Prozessliste (#15).
- Option `color_mode` (`auto`, `truecolor`, `256`, `none`). Mit `auto` weicht rbtop auf
  256 Farben aus, wo 24-Bit-Farben bekanntermaßen nicht funktionieren: in Terminal.app vor
  macOS 26 und in GNU screen (#14).
- `NO_COLOR` wird beachtet: keine Farben, die Auswahl invertiert, der leere Teil der
  Balken als Punkte (#14).

### Behoben
- NVIDIA: Die GPU-Zeile verschwindet nicht mehr kurz, wenn das Aktualisierungsintervall
  geändert wird.

## [0.5.0] - 2026-12-28

Container-Image, Doku-Seite und signierte Releases. rbtop selbst verhält sich wie in 0.4.2.

### Neu
- Container-Image `ghcr.io/gbomacfly/rbtop` für amd64 und arm64: das statische
  Release-Programm und die Themes, etwa 1,5 MB. Gebaut von der Release-CI.
- Doku-Seite auf GitHub Pages auf Englisch und Deutsch, erzeugt aus den READMEs, der
  Man-Page und den anderen Dokumenten des Repositorys.
- Release-Dateien und Container-Image haben einen signierten Herkunftsnachweis:
  `gh attestation verify <file> --repo gbomacfly/rbtop` belegt, dass eine Datei von der CI
  dieses Repositorys gebaut wurde.
- `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md` und `ACCESSIBILITY.md`; diese und
  `SECURITY.md` gibt es auch auf Deutsch.
- Formulare für Fehlermeldungen, Ideen und Hardware-Berichte, eine Vorlage für Pull
  Requests.

### Geändert
- Release-CI: Ein einziger Job veröffentlicht alle Dateien, nachdem er sie geprüft hat.
  Vorher luden fünf Jobs gleichzeitig in dasselbe Release hoch. Von Hand gestartet, baut
  und prüft der Workflow die Dateien, ohne sie zu veröffentlichen.
- Die CI testet auch unter Linux auf arm64 und mit Rust 1.77.

### Behoben
- `cargo install --locked rbtop` und `cargo build --locked` scheiterten mit Rust 1.77, der
  ältesten unterstützten Version, weil `Cargo.lock` ein Format nutzte, das Rust 1.78
  braucht.

## [0.4.2] - 2026-12-16

Ideen aus den Forks von bashtop: Alle 556 Forks und die nicht übernommenen Pull Requests
von bashtop wurden danach durchgesehen, was andere ergänzt haben.

### Neu
- Man-Page: `man rbtop` (Tasten, Optionen, Dateien), installiert vom `.deb`, von Homebrew
  und von `make install`, und in den Release-Archiven enthalten.
- Eintrag im Anwendungsmenü (`rbtop.desktop`) auf Linux-Desktops, öffnet rbtop in einem
  Terminal; installiert vom `.deb` und von `make install`.
- 4 weitere Themes von Arkagedon aus einem nie übernommenen Pull Request für bashtop
  (#213): `dark_green`, `dark_orange`, `dark_red`, `dark_yellow`.

### Behoben
- Prozessliste: Eine schmale Spalte Arguments lief in den nächsten Titel
  („ArgumentsThreads:“ bei 120 Spalten). Zwischen Spaltentiteln bleibt jetzt immer ein
  Leerzeichen, und die Spalte heißt „Args:“, wenn „Arguments:“ nicht passt.

## [0.4.1] - 2026-11-29

### Behoben
- Der Hintergrund-Thread eines Netzlaufwerks wachte zwischen zwei Lesevorgängen alle
  100 ms auf, um zu prüfen, ob er enden soll. Das verdoppelte die CPU-Last von rbtop im
  Leerlauf (0,12 % statt 0,07 % eines Kerns bei einem Netzlaufwerk). Er schläft jetzt das
  ganze Intervall und wird nur zum Beenden geweckt.

### Geändert
- Benchmark mit 0.4.1 wiederholt (README, Diagramme, `bench/results-2026-11-29.jsonl`).

## [0.4.0] - 2026-11-29

Netzlaufwerke in der Disks-Box.

### Neu
- Netzlaufwerke in der Disks-Box, unter den lokalen Laufwerken: NFS, SMB/CIFS, Ceph,
  GlusterFS, sshfs, rclone, s3fs und davfs unter Linux; SMB, NFS, AFP, WebDAV und macFUSE
  unter macOS. Jede Zeile zeigt den Servernamen; NFS-Laufwerke (und SMB-Freigaben, wo der
  Kernel es meldet) zeigen Lese- und Schreibraten.
- Netzlaufwerke werden von je einem Hintergrund-Thread gelesen, nie in der Hauptschleife:
  Ein Server, der nicht mehr antwortet, erscheint als **no response** (in Rot, mit der
  zuletzt bekannten Größe), sobald eine Anfrage seit 3 s offen ist, also etwa innerhalb des
  Aktualisierungsintervalls plus 3 s. rbtop selbst hängt nie, und Beenden klappt sofort.
  Die Option `show_net_disks` (standardmäßig an) blendet sie aus.
- `SECURITY.md`: wie man Sicherheitsprobleme vertraulich meldet.

### Geändert
- Releases auf crates.io nutzen Trusted Publishing (OIDC, kurzlebiges Token pro Lauf) statt
  eines gespeicherten API-Tokens.
- Dependabot hält die festgelegten GitHub Actions und das Crate `libc` aktuell.
- CI: actions/checkout 7.0.1 und action-gh-release 3.0.4 (Node 24); checkout legt keine
  Git-Zugangsdaten mehr im Arbeitsverzeichnis ab (`persist-credentials: false`).

## [0.3.4] - 2026-11-28

Pakete: Homebrew, Debian-Pakete und crates.io.

### Neu
- Homebrew-Tap: `brew install gbomacfly/tap/rbtop` (fertige Programme für macOS und Linux,
  die Release-CI aktualisiert die Formel bei jedem Tag).
- `.deb`-Pakete für amd64 und arm64 (statischer musl-Build) bei jedem Release.
- crates.io: `cargo install rbtop`, und `cargo binstall rbtop` für die fertigen Programme
  aus dem Release.
- Themes werden auch in `<prefix>/share/rbtop/themes` neben dem Verzeichnis `bin/` des
  Programms gefunden (Homebrew Cellar, Linuxbrew, jeder PREFIX von `make install`).

### Behoben
- Tippen im Prozessfilter setzt die Auswahl ausdrücklich auf die erste Zeile der
  gefilterten Liste. Vorher verließ es sich darauf, dass der bisher oberste Prozess oben
  bleibt, was eine Aktualisierung zwischen zwei Tastendrücken ändern konnte.

## [0.3.3] - 2026-11-28

Zweite Hälfte der Code-Prüfung: die weniger dringenden Funde und Aufräumarbeiten.

### Behoben
- Dialog zum Beenden: Ein Prozess, der zwischen Öffnen und Bestätigen des Dialogs endet
  (oder dessen PID ein neuer Prozess bekommen hat), erhält kein Signal mehr; der Dialog
  meldet stattdessen „Process is gone“. Geprüft wird die Startzeit.
- „+Tree“ kann bei einem zufällig entstandenen Kreis aus Eltern- und Kindprozessen nicht
  mehr endlos laufen und sammelt den Baum in einem Durchgang statt mit einer Suche über
  alle Prozesse pro Kind.
- Ein Klick auf einen Knopf beim Tippen eines Filters hängt nicht mehr den Buchstaben des
  Knopfs an den Filter; die Eingabe endet, und der Knopf wirkt.
- Die Akku-Anzeige überdeckt in schmalen Terminals (80 Spalten) nicht mehr die Uhr: Ihr
  Balken schrumpft oder entfällt, und die Anzeige fällt weg, bevor sie etwas überdeckt.
- Kombinierende Zeichen und andere Zeichen ohne Breite verschieben keine Prozesszeilen
  mehr. Zerlegte lateinische Buchstaben (macOS speichert Namen in NFD) werden
  zusammengesetzt, „U“ + „¨“ erscheint als „Ü“.
- Linux: Auf Systemen mit zwei CPU-Sockeln zeigten die Kerntemperaturen des zweiten Sockels
  die Werte des ersten (die Kernnummern wiederholen sich pro Sockel).
- Die Konfiguration wird in eine temporäre Datei geschrieben und dann umbenannt, sie kann
  also nicht mehr abgeschnitten zurückbleiben. Werte dürfen jetzt `"` enthalten.
- macOS: Ein USB-Laufwerk, das unter derselben Nummer diskN wie ein vorher entferntes
  eingesteckt wird, zeigt wieder Disk-I/O.
- nvidia-smi wird mit dem neuen Intervall neu gestartet, wenn sich die Aktualisierungszeit
  ändert.
- macOS: Der Ersatzweg für Temperaturen über HID mittelt die Sensoren wie der Weg über SMC.
- `--help` nennt die richtige Stelle der Zeitmessungen von `-d`.

### Geändert
- CI: Zu jedem Release-Archiv gibt es eine `.sha256`-Datei, GitHub Actions sind auf
  Commit-Hashes festgelegt, cross auf 0.2.5, und ein eigener Clippy-Job (`-D warnings`,
  Linux und macOS) läuft bei jedem Push.
- Die älteste unterstützte Rust-Version steht in Cargo.toml (`rust-version = "1.77"`).
- Keine Clippy-Warnungen mehr.

## [0.3.2] - 2026-11-28

Korrekturen für Sicherheit und Robustheit aus einer vollständigen Code-Prüfung.

### Sicherheit
- Linux: Ein Prozess, dessen Name kein gültiges UTF-8 ist (gesetzt mit
  `prctl(PR_SET_NAME)`), fehlte ganz in der Prozessliste, ein Prozess konnte sich also
  verstecken. Namen werden jetzt als Bytes gelesen und ungültige Bytes als `�` angezeigt.
- PID 0 und PID 1 bekommen nie ein Signal, auch nicht über „+Tree“. Unter macOS ist
  `kernel_task` PID 0, und `kill(0, …)` träfe die Prozessgruppe von rbtop selbst; ein
  Signal an init, systemd oder launchd legt das ganze System lahm.
- C1-Steuerzeichen (z. B. U+009B, in manchen Terminals ein CSI aus einem Byte),
  Zeichen zum Umkehren der Schreibrichtung und Zeichen ohne Breite in Prozessnamen und
  Befehlszeilen werden ersetzt, bevor sie das Terminal erreichen.

### Behoben
- Escape-Sequenzen, die auf mehrere Lesevorgänge verteilt ankommen (langsame
  SSH-Verbindungen), werden nicht mehr zu Esc plus einzelnen Zeichen: Eine Pfeiltaste
  konnte das Menü öffnen, ein Mausklick `;15M` in den Filter schreiben. Ein einzelnes Esc
  gilt nach 50 ms als Esc.
- Die Auswahl folgt der PID des Prozesses, wenn die Liste neu sortiert wird, statt auf
  derselben Zeile zu bleiben (und unbemerkt auf einen anderen Prozess zu zeigen).
- nvidia-smi startet mit normaler Signalbehandlung und endet deshalb zusammen mit rbtop (es
  erbte das von Rust ignorierte SIGPIPE und konnte weiterlaufen). Beenden hängt nicht mehr
  an einem blockierten nvidia-smi (SIGKILL nach 500 ms).
- `sudo rbtop` mit dem HOME des Benutzers (unter macOS der Standard) hinterlässt kein
  `~/.config/rbtop` mehr, das root gehört und in das spätere normale Läufe nicht schreiben
  können. Ein schon vorhandenes muss einmal mit
  `sudo chown -R "$USER" ~/.config/rbtop` korrigiert werden.
- Linux: USB-Laufwerke, die udisks unter `/run/media/<user>/` einhängt, erscheinen wieder.
- Linux: Anhalten und Fortsetzen klappt auch bei Prozessen, deren Name kein UTF-8 ist.

### Dokumentation
- README auf Englisch, deutsche Fassung in `README.de.md`.
- Benchmark rbtop gegen bashtop mit Diagramm, Skripten und Rohdaten (`bench/`).

## [0.3.1] - 2026-11-27

### Behoben
- macOS: kein falsches „BAT 0%“ mehr auf Desktop-Macs (Mac mini, Studio), die einen
  Akku-Dienst mit `BatteryInstalled = No` melden.
- macOS: Pro Aktualisierung wird nur eine gleichmäßig verteilte Auswahl von höchstens 6
  CPU- und 3 GPU-Temperatursensoren des SMC gelesen; vorher dauerte das Sammeln auf einem
  M4 etwa 17 ms.

## [0.3.0] - 2026-11-27

### Neu
- macOS: CPU- und GPU-Temperaturen aus dem SMC (Apple Silicon und Intel), mit den
  IOHID-Sensoren als Ersatz.
- macOS: Disk-I/O pro Volume (APFS-Volumes werden ihrem physischen Laufwerk zugeordnet).
- macOS: GPU-Last aus IOAccelerator.
- macOS: Akkustand.

## [0.2.1] - 2026-11-27

### Behoben
- Die Spalte Arguments trennte die Befehlszeile am ersten Leerzeichen, deshalb zeigte
  `/Applications/Google Chrome.app/…` als Argumente `Chrome.app/…`. Programm und Argumente
  werden jetzt an argv[0] getrennt (Linux und macOS).
- macOS: `/System/Volumes/Data` wird nicht mehr aufgeführt; es wiederholte nur die Zeile
  von root.

## [0.2.0] - 2026-11-27

### Neu
- Portierung auf macOS: gleiche Oberfläche, Tasten und Konfiguration. CPU, Speicher (nach
  der Definition der Aktivitätsanzeige), Swap, Laufwerke, Netzwerk und Prozesse über native
  APIs.
- Fertige Programme für macOS: aarch64, x86_64 und universal.

### Geändert
- Die Eingabe wartet mit `select()` statt `poll()` (`poll()` unterstützt unter macOS keine
  TTYs).
- Benutzernamen über `getpwuid_r`, damit auch unter Linux Benutzer aus LDAP/sssd aufgelöst
  werden.
- `make install` funktioniert mit dem install von BSD (kein `install -D`).

## [0.1.3] - 2026-11-26

### Neu
- Der Titel der sortierten Spalte ist hervorgehoben, mit ▲/▼ für die Richtung.

### Geändert
- Allgemeine Namen virtueller CPUs werden gekürzt: „QEMU vCPU“, „KVM vCPU“.

## [0.1.2] - 2026-11-26

### Geändert
- Lesbare Namen für Laufwerke: `/srv/dev-disk-by-label-X` von OpenMediaVault erscheint als
  `X`, `dev-disk-by-uuid-…` als `uuid-<8 Zeichen>`; Namen dürfen bis zu 20 Spalten nutzen.
- Ein mehrfach eingehängtes Gerät (Bind-Mounts) steht nur einmal in der Liste, unter dem
  schönsten Einhängepunkt.
- Die Zeitmessungen von `-d` stehen jetzt im Rahmen der CPU-Box, statt eine Prozesszeile zu
  verdecken.

## [0.1.1] - 2026-11-26

### Neu
- Ein Klick auf einen Spaltentitel der Prozesse sortiert danach, ein zweiter kehrt die
  Reihenfolge um.

## [0.1.0] - 2026-11-25

### Neu
- Erstes Release: bashtop, neu geschrieben in Rust, mit gleichem Layout, gleichen Tasten,
  gleichem Config- und Theme-Format, dazu die umsetzbaren Feature-Requests aus den Issues
  von bashtop (#17, #26/#221, #48, #63, #73, #97, #119, #185, #199).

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
