# Contributing to rbtop

**English** · [Deutsch](CONTRIBUTING.de.md)

Bug reports, ideas and pull requests are welcome, in English or German. The
[code of conduct](CODE_OF_CONDUCT.md) applies. Please report security problems
privately, see [SECURITY.md](SECURITY.md).

rbtop is fully vibe-coded: an AI wrote the code. Reviews by people who know Rust, Linux
or macOS internals are therefore especially useful. AI-assisted contributions are fine
too, as long as you have tested them and say so.

## Reporting a bug

Open an [issue](https://github.com/gbomacfly/rbtop/issues) with:

- the output of `rbtop --version`, and how you installed it
- operating system, hardware, terminal and its size
- what you expected and what happened; a screenshot helps with display problems

Reports from hardware that has not been tested yet are valuable even when everything
works. The README lists it under "Tested / not tested".

## Pull requests

For anything larger, open an issue first. Then:

```sh
cargo test --release
cargo clippy --release --all-targets -- -D warnings
```

The CI runs both on Linux and macOS. `tests/ui.rs` starts rbtop in a pseudo terminal,
presses keys and reads the screen; it signals only processes that it started itself. For
new keys or dialogs, add a test there. The test with random input prints its seed when it
fails, `RBTOP_UI_SEED=<seed> cargo test --release random_input` repeats it.

In addition:

- **Speed is the point.** Changes to collecting or drawing must not raise the CPU load.
  `rbtop -d` shows the timings, `bench/bench.py` measures the whole program. The CI job
  `load` compares each change with the last release (`bench/compare.py OLD NEW`, Linux).
- **Keys stay as in bashtop.** New functions get keys that are still free.
- **No new dependencies** without a good reason; so far `libc` is the only one.
- **Platforms:** Linux and macOS. Say what you ran on real hardware and what only
  compiled.
- **Languages:** the interface is in English and German, new texts go in as
  `lang.t("English", "Deutsch")`. JSON output and key bindings are the same in every
  language.
- **Documentation:** keep `README.md` and `README.de.md` identical in content, add new
  options and keys to `rbtop.1` and `rbtop.de.1`, and describe the change under
  "Unreleased" in `CHANGELOG.md` and `CHANGELOG.de.md`.

Contributions are licensed under [Apache-2.0](LICENSE), like the project.

## Documentation site

The [site](https://gbomacfly.github.io/rbtop/) is generated from the Markdown files and
the man page. To preview it (needs `mandoc`):

```sh
pip install -r docs/site/requirements.txt
python3 docs/site/build.py _site
python3 -m http.server -d _site
```

## Screenshots

If a change alters how rbtop looks, take the pictures in `docs/` again (Linux, needs root,
gcc and Chrome or Chromium):

```sh
cargo build --release
pip install pyte pillow
sudo python3 docs/screenshots/shoot.py
```

The script runs the real rbtop on an invented computer. Please don't use pictures of real
machines: they show host names, processes and addresses.
