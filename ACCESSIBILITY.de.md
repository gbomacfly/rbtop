# Barrierefreiheit

[English](ACCESSIBILITY.md) · **Deutsch**

rbtop ist ein bildschirmfüllendes Terminalprogramm. Hier steht, was geht und was nicht. Das
ist eine Selbsteinschätzung anhand des Codes, ein Test mit assistiver Technik steht noch aus.

## Was funktioniert

- **Tastatur:** Jede Funktion hat eine Taste, die Maus ist optional und abschaltbar (Option
  `mouse`). Keine Funktion verlangt gedrückt gehaltene Tasten oder hat ein Zeitlimit.
- **Farbe ist nicht der einzige Informationsträger:** Auslastung, Temperaturen und Raten
  stehen auch als Zahl da. Die ausgewählte Zeile ist farbig und zusätzlich fett.
- **Kontrast und Farben:** 13 Themes sind dabei, darunter `greyscale` und die hellen Themes
  `whiteout` und `flat-remix-light`. Jedes Theme für bashtop, bpytop oder btop
  funktioniert, du kannst also eines mit dem nötigen Kontrast schreiben.
- **Ohne Farben:** Mit gesetztem `NO_COLOR` oder der Option `color_mode="none"` schickt
  rbtop keine Farben und nutzt die des Terminals. Die Auswahl erscheint invertiert, der
  leere Teil eines Balkens als Punkte.
- **Die Schriftgröße** bestimmt das Terminal. rbtop braucht mindestens 80×24 Zeichen, das
  begrenzt die Vergrößerung auf kleinen Bildschirmen.
- **Weniger Bewegung:** Mit größerem `update_ms` ändert sich die Anzeige seltener,
  `draw_clock=""` entfernt die Uhr, die jede Sekunde umspringt.

- **Reiner Text:** `rbtop --once` gibt alle Werte einmal als Text aus, eine Angabe pro
  Zeile, ohne Rahmen, Tabellen und Graphen, und beendet sich. Das ist der Weg für
  Screenreader.
- **Sprache:** Oberfläche und Textausgabe gibt es auf Deutsch und Englisch, je nach Locale
  oder Option `language`.

## Was nicht funktioniert

- **Screenreader in der Oberfläche:** rbtop zeichnet Teile des Bildschirms an beliebigen
  Stellen neu und besteht aus Rahmen, Balken und Braille-Graphen. Screenreader lesen das
  schlecht oder gar nicht vor. Die Werte liefert `rbtop --once`. Prozesse beenden oder
  anhalten geht nur in der Oberfläche, nimm stattdessen `kill`.

## Barrieren melden

Bitte ein [Issue](https://github.com/gbomacfly/rbtop/issues) mit dem Label `accessibility`
öffnen, oder die Barriere einfach beschreiben, wenn du keine Labels setzen kannst. Hilfreich
sind Terminal, Betriebssystem und die verwendete assistive Technik.
