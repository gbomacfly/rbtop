#!/usr/bin/env python3
"""Builds the documentation site from the Markdown files and the man pages.

usage: build.py OUTPUT_DIR   (needs markdown-it-py and mandoc)

The repository files stay the only source: nothing is written twice. Fails on a
relative link that points to a file or heading that does not exist, and if the two
changelogs differ in their versions or issue numbers.
"""
import html
import posixpath
import re
import shutil
import subprocess
import sys
from pathlib import Path

from markdown_it import MarkdownIt

ROOT = Path(__file__).resolve().parents[2]
REPO = "https://github.com/gbomacfly/rbtop"

# source file -> (page directory, language, name in the menu)
PAGES = {
    "README.md": ("", "en", "Overview"),
    "rbtop.1": ("man/", "en", "Man page"),
    "CHANGELOG.md": ("changelog/", "en", "Changelog"),
    "CONTRIBUTING.md": ("contributing/", "en", "Contributing"),
    "ACCESSIBILITY.md": ("accessibility/", "en", "Accessibility"),
    "SECURITY.md": ("security/", "en", "Security"),
    "CODE_OF_CONDUCT.md": ("code-of-conduct/", "en", "Code of conduct"),
    "README.de.md": ("de/", "de", "Übersicht"),
    "rbtop.de.1": ("de/man/", "de", "Man-Page"),
    "CHANGELOG.de.md": ("de/changelog/", "de", "Changelog"),
    "CONTRIBUTING.de.md": ("de/contributing/", "de", "Mitmachen"),
    "ACCESSIBILITY.de.md": ("de/accessibility/", "de", "Barrierefreiheit"),
    "SECURITY.de.md": ("de/security/", "de", "Sicherheit"),
    "CODE_OF_CONDUCT.de.md": ("de/code-of-conduct/", "de", "Verhaltenskodex"),
}
LABELS = {
    "en": {"skip": "Skip to content", "toc": "On this page", "menu": "Pages", "foot": "Generated from the files in the"},
    "de": {"skip": "Zum Inhalt springen", "toc": "Auf dieser Seite", "menu": "Seiten", "foot": "Erzeugt aus den Dateien im"},
}
ALERT = re.compile(r"<blockquote>\s*<p>\[!(\w+)\]\s*")


def slug(text):
    """Heading ids as GitHub builds them."""
    return re.sub(r"[^\w\- ]", "", text.lower()).replace(" ", "-")


def rel(target, page):
    up = posixpath.relpath(target or ".", page or ".")
    return "./" if up == "." else up + ("/" if target.endswith("/") or not target else "")


def link(url, src, page, used):
    """Rewrites a repository-relative link for the page it appears on."""
    if re.match(r"[a-z]+:|#", url):
        return url
    path, _, anchor = url.partition("#")
    path = posixpath.normpath(posixpath.join(posixpath.dirname(src), path))
    if not (ROOT / path).exists():
        sys.exit(f"broken link: {url}")
    if path in PAGES:
        return rel(PAGES[path][0], page) + ("#" + anchor if anchor else "")
    if re.search(r"\.(png|svg)$", path):
        used.add(path)
        return rel(path, page)
    return f"{REPO}/blob/main/{path}"


def render_markdown(src, page, used):
    md = MarkdownIt("commonmark", {"html": True}).enable("table")
    tokens = md.parse((ROOT / src).read_text(encoding="utf-8"))
    toc, title = [], "rbtop"
    for i, t in enumerate(tokens):
        if t.type == "heading_open":
            text = "".join(c.content for c in tokens[i + 1].children if c.type in ("text", "code_inline"))
            t.attrSet("id", slug(text))
            if t.tag == "h1":
                title = text
            elif t.tag == "h2":
                toc.append((slug(text), text))
    body = md.renderer.render(tokens, md.options, {})
    body = re.sub(r'(href|src|srcset)="([^"]+)"', lambda m: f'{m[1]}="{link(html.unescape(m[2]), src, page, used)}"', body)
    body = ALERT.sub("<blockquote><p>", body)
    body = body.replace("<table>", '<div class="table" tabindex="0"><table>').replace("</table>", "</table></div>")
    body = body.replace("<pre>", '<pre tabindex="0">')
    ids = set(re.findall(r' id="([^"]+)"', body))
    for a in re.findall(r'href="#([^"]+)"', body):
        if a not in ids:
            sys.exit(f"{src}: no heading for #{a}")
    return title, toc, body


def render_man(src):
    out = subprocess.run(["mandoc", "-Thtml", "-Ofragment", str(ROOT / src)], check=True, capture_output=True, text=True).stdout
    toc = [(m[1], re.sub(r"<[^>]+>", "", m[2])) for m in re.finditer(r'<h[12] class="Sh" id="([^"]+)">(.*?)</h[12]>', out, re.S)]
    return "rbtop(1)", [(i, t.strip().capitalize()) for i, t in toc], f'<h1>rbtop(1)</h1><div class="man">{out}</div>'


def check_changelogs():
    """Every version has to be in both changelogs, with the same issues."""
    def versions(name):
        parts = re.split(r"^## \[(.+?)\].*$", (ROOT / name).read_text(encoding="utf-8"), flags=re.M)
        return {v: sorted(set(re.findall(r"#\d+", text))) for v, text in zip(parts[1::2], parts[2::2])}
    en, de = versions("CHANGELOG.md"), versions("CHANGELOG.de.md")
    bad = [v for v in {**en, **de} if en.get(v) != de.get(v)]
    if bad:
        sys.exit("CHANGELOG.md and CHANGELOG.de.md differ in: " + ", ".join(bad))


def main():
    check_changelogs()
    out = Path(sys.argv[1])
    shutil.rmtree(out, ignore_errors=True)
    used = set()
    for src, (page, lang, _) in PAGES.items():
        title, toc, body = render_man(src) if src.endswith(".1") else render_markdown(src, page, used)
        lab = LABELS[lang]
        menu = [(s, p[2]) for s, p in PAGES.items() if p[1] == lang]
        nav = "".join(
            f'<a href="{rel(PAGES[s][0], page)}"{" aria-current=page" if s == src else ""}>{n}</a>'
            for s, n in menu)
        twin = page.removeprefix("de/") if lang == "de" else "de/" + page
        other = next((s for s, p in PAGES.items() if p[0] == twin), "README.de.md")
        ol = "en" if lang == "de" else "de"
        items = "".join(f'<li><a href="#{i}">{html.escape(t)}</a></li>' for i, t in toc)
        full = title if title.startswith("rbtop") else f"{title} – rbtop"
        doc = f"""<!doctype html>
<html lang="{lang}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>{html.escape(full)}</title>
<link rel="stylesheet" href="{rel("style.css", page)}">
</head>
<body>
<a class="skip" href="#main">{lab["skip"]}</a>
<header><b>rbtop</b>{nav}<a href="{REPO}">GitHub</a><a class="lang" lang="{ol}" hreflang="{ol}" href="{rel(PAGES[other][0], page)}">{"English" if ol == "en" else "Deutsch"}</a></header>
<div class="wrap">
<nav class="toc" aria-label="{lab["toc"]}"><ul>{items}</ul></nav>
<main id="main">
{body}</main>
</div>
<footer>{lab["foot"]} <a href="{REPO}">Repository</a>. Apache-2.0.</footer>
</body>
</html>
"""
        f = out / page / "index.html"
        f.parent.mkdir(parents=True, exist_ok=True)
        f.write_text(doc, encoding="utf-8")
    for p in used:
        (out / p).parent.mkdir(parents=True, exist_ok=True)
        shutil.copy(ROOT / p, out / p)
    shutil.copy(Path(__file__).with_name("style.css"), out / "style.css")
    print(f"{len(PAGES)} pages, {len(used)} images")


main()
