# Zu rbtop beitragen

[English](CONTRIBUTING.md) · **Deutsch**

Fehlerberichte, Ideen und Pull Requests sind willkommen, auf Deutsch oder Englisch. Es
gilt der [Verhaltenskodex](CODE_OF_CONDUCT.de.md). Sicherheitslücken bitte vertraulich
melden, siehe [SECURITY.de.md](SECURITY.de.md).

rbtop ist komplett vibe-gecoded: Den Code hat eine KI geschrieben. Reviews von Menschen,
die sich mit Rust oder den Interna von Linux und macOS auskennen, helfen deshalb besonders.
Beiträge mit KI-Hilfe sind ebenfalls in Ordnung, solange du sie getestet hast und es
dazusagst.

## Fehler melden

Bitte ein [Issue](https://github.com/gbomacfly/rbtop/issues) öffnen, mit:

- der Ausgabe von `rbtop --version` und dem Installationsweg
- Betriebssystem, Hardware, Terminal und dessen Größe
- was du erwartet hast und was passiert ist; bei Anzeigefehlern hilft ein Screenshot

Rückmeldungen von noch nicht getesteter Hardware sind auch dann wertvoll, wenn alles
funktioniert. Das README führt sie unter „Getestet / nicht getestet“ auf.

## Pull Requests

Bei größeren Änderungen bitte zuerst ein Issue öffnen. Danach:

```sh
cargo test --release
cargo clippy --release --all-targets -- -D warnings
```

Die CI führt beides unter Linux und macOS aus. `tests/ui.rs` startet rbtop in einem
Pseudo-Terminal, drückt Tasten und liest den Bildschirm; Signale bekommen dabei nur
Prozesse, die der Test selbst gestartet hat. Für neue Tasten oder Dialoge dort bitte einen
Test ergänzen. Der Test mit Zufallseingaben gibt seinen Startwert aus, wenn er
fehlschlägt, `RBTOP_UI_SEED=<Wert> cargo test --release random_input` wiederholt ihn.

Außerdem gilt:

- **Speed ist der Zweck.** Änderungen am Sammeln oder Zeichnen dürfen die CPU-Last nicht
  erhöhen. `rbtop -d` zeigt die Zeiten, `bench/bench.py` misst das ganze Programm. Der
  CI-Job `load` vergleicht jede Änderung mit dem letzten Release (`bench/compare.py ALT NEU`,
  Linux).
- **Die Tasten bleiben wie in bashtop.** Neue Funktionen bekommen noch freie Tasten.
- **Keine neuen Abhängigkeiten** ohne guten Grund; bisher ist `libc` die einzige.
- **Plattformen:** Linux und macOS. Schreib dazu, was auf echter Hardware gelaufen ist und
  was nur kompiliert wurde.
- **Sprachen:** Die Oberfläche gibt es auf Englisch und Deutsch, neue Texte stehen als
  `lang.t("English", "Deutsch")` im Code. JSON-Ausgabe und Tasten sind in jeder Sprache
  gleich.
- **Doku:** `README.md` und `README.de.md` inhaltlich gleich halten, neue Optionen und
  Tasten in `rbtop.1` und `rbtop.de.1` eintragen und die Änderung unter „Unreleased“ in
  `CHANGELOG.md` und `CHANGELOG.de.md` beschreiben.

Beiträge stehen wie das Projekt unter [Apache-2.0](LICENSE).

## Doku-Seite

Die [Seite](https://gbomacfly.github.io/rbtop/de/) entsteht aus den Markdown-Dateien und
der Man-Page. So siehst du sie lokal an (braucht `mandoc`):

```sh
pip install -r docs/site/requirements.txt
python3 docs/site/build.py _site
python3 -m http.server -d _site
```

## Screenshots

Ändert sich das Aussehen von rbtop, bitte die Bilder in `docs/` neu aufnehmen (Linux,
braucht root, gcc und Chrome oder Chromium):

```sh
cargo build --release
pip install pyte pillow
sudo python3 docs/screenshots/shoot.py
```

Das Skript lässt das echte rbtop auf einem erfundenen Rechner laufen. Bitte keine Bilder
von echten Rechnern: Darauf stehen Hostnamen, Prozesse und Adressen.
