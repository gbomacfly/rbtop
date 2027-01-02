# Security policy

**English** · [Deutsch](SECURITY.de.md)

rbtop often runs as root and can send signals to any process, so security
reports are taken seriously.

## Supported versions

Only the latest release gets fixes. Please check that the problem still exists
in the current version before reporting.

## Reporting a vulnerability

Please **do not open a public issue** for security problems. Report them
privately through GitHub instead:
[Report a vulnerability](https://github.com/gbomacfly/rbtop/security/advisories/new)
(repository tab "Security" → "Report a vulnerability").

Helpful in a report: rbtop version (`rbtop --version`), operating system, how to
reproduce it, and what an attacker gains (for example a process that hides from
the list, terminal escape injection through process names, or a signal that
reaches a process it should not).

You get an answer within a week. Once a fix is released, the advisory is
published together with the fixed version, with credit unless you prefer to
stay anonymous.

## Scope

In scope: rbtop itself (the code in this repository), the release binaries and
packages built by its CI, the container images on ghcr.io and Docker Hub, the Homebrew
formula in [gbomacfly/homebrew-tap](https://github.com/gbomacfly/homebrew-tap) and the
apt package source [gbomacfly/apt](https://github.com/gbomacfly/apt).

Out of scope: the bundled themes from bashtop, and problems that require an
attacker who can already write to the user's config directory or replace the
rbtop binary.
