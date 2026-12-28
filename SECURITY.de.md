# Sicherheitsrichtlinie

[English](SECURITY.md) · **Deutsch**

rbtop läuft oft als root und kann Signale an beliebige Prozesse schicken, deshalb werden
Sicherheitsmeldungen ernst genommen.

## Unterstützte Versionen

Korrekturen gibt es nur für die neueste Version. Bitte prüfe vor einer Meldung, ob das
Problem dort noch besteht.

## Eine Sicherheitslücke melden

Bitte **kein öffentliches Issue** für Sicherheitsprobleme öffnen, sondern vertraulich über
GitHub melden:
[Sicherheitslücke melden](https://github.com/gbomacfly/rbtop/security/advisories/new)
(Reiter „Security“ im Repository → „Report a vulnerability“).

Hilfreich sind die Version (`rbtop --version`), das Betriebssystem, der Weg zum
Reproduzieren und was ein Angreifer gewinnt (zum Beispiel ein Prozess, der sich in der
Liste versteckt, eingeschleuste Terminal-Steuerzeichen über Prozessnamen oder ein Signal,
das einen falschen Prozess erreicht).

Du bekommst innerhalb einer Woche eine Antwort. Sobald eine Korrektur veröffentlicht ist,
erscheint die Meldung zusammen mit der korrigierten Version, mit Nennung deines Namens,
außer du möchtest anonym bleiben.

## Geltungsbereich

Dazu gehören: rbtop selbst (der Code in diesem Repository), die von der CI gebauten
Release-Binaries und Pakete sowie die Homebrew-Formel in
[gbomacfly/homebrew-tap](https://github.com/gbomacfly/homebrew-tap).

Nicht dazu gehören: die mitgelieferten Themes aus bashtop und Probleme, für die ein
Angreifer bereits in das Config-Verzeichnis des Benutzers schreiben oder die rbtop-Binary
ersetzen können muss.
