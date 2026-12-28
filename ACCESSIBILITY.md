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
- **Without colours:** with `NO_COLOR` set, or the option `color_mode="none"`, rbtop sends
  no colours and uses those of the terminal. The selection is shown in reverse video, the
  empty part of a meter as dots.
- **Text size** is up to the terminal. rbtop needs at least 80×24 characters, which limits
  how far you can enlarge the text on a small screen.
- **Less movement:** a longer `update_ms` makes the display change less often, and
  `draw_clock=""` removes the clock that changes every second.

- **Plain text:** `rbtop --once` prints all values once as text, one fact per line, without
  boxes, tables or graphs, and exits. This is the way to use rbtop with a screen reader.
- **Language:** the interface and the text output are in English or German, following the
  locale or the option `language`.

## What does not work

- **Screen readers in the interface:** rbtop redraws parts of the screen at arbitrary
  positions, and draws boxes, bars and braille graphs. Screen readers read that poorly or
  not at all. Use `rbtop --once` for the values. Ending or pausing processes works in the
  interface only; use `kill` instead.

## Reporting barriers

Please open an [issue](https://github.com/gbomacfly/rbtop/issues) with the label
`accessibility`, or just mention the barrier if you cannot set labels. It helps to know
the terminal, the operating system and the assistive technology you use.
