# rbtop

**bashtop rewritten in Rust:** CPU, memory, disks, network, GPU and processes in the terminal. Same layout and keys as the original, at a fraction of the CPU cost. In English and German.

**English** · [Deutsch](#deutsch)

![rbtop](https://raw.githubusercontent.com/gbomacfly/rbtop/main/docs/screenshot.png)

## Run

```sh
docker run --rm -it --pid=host --network=host -e LANG \
  -v /:/host:ro -v /etc/passwd:/etc/passwd:ro \
  -v /var/lib/docker/containers:/var/lib/docker/containers:ro \
  -v rbtop-config:/root/.config/rbtop \
  gbomacfly/rbtop
```

`--pid=host` shows the processes of the host, `--network=host` its network devices. The mounts provide disks, user names and container names, and keep the settings; each of them is optional. `-e LANG` passes on the language.

rbtop can send signals to processes, with these options also to those of the host.

## Tags

- `latest`: the newest release
- `X.Y.Z`: a fixed version

For Linux hosts, amd64 and arm64. The image contains only the static binary and the themes. It is an exact copy of `ghcr.io/gbomacfly/rbtop`. On macOS, Docker only shows its Linux VM: use `brew install gbomacfly/tap/rbtop` there.

## Links

- [Source and issues](https://github.com/gbomacfly/rbtop)
- [Documentation](https://gbomacfly.github.io/rbtop/)
- [Changelog](https://github.com/gbomacfly/rbtop/blob/main/CHANGELOG.md)

All code was written by an AI (Claude, Anthropic) and has not been reviewed line by line by a human. License: Apache-2.0.

## Deutsch

**bashtop in Rust:** CPU, Speicher, Laufwerke, Netzwerk, GPU und Prozesse im Terminal. Aussehen und Tasten wie im Original, bei einem Bruchteil der CPU-Last. Auf Deutsch und Englisch.

![rbtop auf Deutsch](https://raw.githubusercontent.com/gbomacfly/rbtop/main/docs/screenshot.de.png)

Der Startbefehl steht oben. `--pid=host` zeigt die Prozesse des Hosts, `--network=host` seine Netzwerkgeräte. Die Mounts liefern Laufwerke, Benutzernamen und Container-Namen und behalten die Einstellungen; jeder davon ist optional. `-e LANG` gibt die Sprache weiter.

rbtop kann Prozessen Signale schicken, mit diesen Optionen auch denen des Hosts.

Für Linux-Hosts, amd64 und arm64. `latest` ist die neueste Version, `X.Y.Z` eine feste. Das Image ist eine exakte Kopie von `ghcr.io/gbomacfly/rbtop`. Unter macOS zeigt Docker nur seine Linux-VM, dort besser `brew install gbomacfly/tap/rbtop`.

[Deutsche Anleitung](https://github.com/gbomacfly/rbtop/blob/main/README.de.md)

Der Code stammt komplett von einer KI (Claude, Anthropic) und wurde nicht Zeile für Zeile von einem Menschen geprüft. Lizenz: Apache-2.0.
