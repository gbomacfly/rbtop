# Accessibility

**English** · [Deutsch](ACCESSIBILITY.de.md)

rbtop is a full-screen terminal program. This page says what works and what does not. It
is a self-assessment from the code; there has been no test with assistive technology yet.

## What works

- **Keyboard:** every function has a key, the mouse is optional and can be turned off
  (option `mouse`). No function needs a key held down or a time limit.
- **Colour is not the only carrier of information:** usage, temperatures and rates are
  also shown as numbers. The selected row is bold as well as coloured.
- **Contrast and colours:** 13 bundled themes, among them `greyscale`, and the light
  themes `whiteout` and `flat-remix-light`. Any bashtop, bpytop or btop theme works, so
  you can write one with the contrast you need.
- **Text size** is up to the terminal. rbtop needs at least 80×24 characters, which limits
  how far you can enlarge the text on a small screen.
- **Less movement:** a longer `update_ms` makes the display change less often, and
  `draw_clock=""` removes the clock that changes every second.

## What does not work

- **Screen readers:** rbtop redraws parts of the screen at arbitrary positions, and draws
  boxes, bars and braille graphs. Screen readers read that poorly or not at all. There is
  no plain text output. Use `ps`, `top -b` (Linux) or `top -l 1` (macOS) instead.
- **Terminal colours:** rbtop always uses 24-bit colours from its theme. It ignores
  `NO_COLOR` and the palette of the terminal.
- **Language:** the interface is English only.

## Reporting barriers

Please open an [issue](https://github.com/gbomacfly/rbtop/issues) with the label
`accessibility`, or just mention the barrier if you cannot set labels. It helps to know
the terminal, the operating system and the assistive technology you use.
