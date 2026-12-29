#!/usr/bin/env python3
"""Build the documentation: the root site plus one site per language, in site/.

    pip install -r docs/requirements.txt
    python scripts/build_docs.py                 # build and check everything
    python scripts/build_docs.py --lang python   # rebuild one language
    python scripts/build_docs.py --serve         # build, then serve on :8000
"""
import argparse
import html
import json
import os
import re
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import unquote, urljoin, urlsplit

import yaml

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts/docs"))
from languages import CONFIG, LANGUAGES, sources, url  # noqa: E402
from plain_markdown import leftover  # noqa: E402

SITE = ROOT / "site"
BASE = "https://docs.fatoority.com"


# ---------------------------------------------------------------- Building

def mkdocs(config, **environment):
    result = subprocess.run([sys.executable, "-m", "mkdocs", "build", "--strict", "--quiet", "-f", config],
                            cwd=ROOT, env=os.environ | {"NO_MKDOCS_2_WARNING": "1"} | environment, text=True, capture_output=True)
    return result.returncode, (result.stdout + result.stderr).strip()


def build(languages, root):
    """Build the sites; returns the ones that failed."""
    failed = []
    if root:  # First, because it empties site/.
        code, output = mkdocs("mkdocs.yml")
        if code:
            failed.append(f"root site\n{output}")
    with ThreadPoolExecutor(min(len(languages), os.cpu_count() or 2)) as pool:
        jobs = {slug: pool.submit(mkdocs, "mkdocs.language.yml", FATOORITY_DOCS_LANG=slug) for slug in languages}
    for slug, job in jobs.items():
        code, output = job.result()
        if code:
            failed.append(f"{slug}\n{output}")
    return failed


MOVED = """<!doctype html>
<html lang="en"><meta charset="utf-8"><title>Moved</title>
<link rel="canonical" href="{base}{target}">
<script>location.replace("{target}" + location.hash)</script>
<meta http-equiv="refresh" content="0; url={target}">
<p>This page moved to <a href="{target}">{target}</a>.</p>
"""
SPLIT_HEAD = """<link rel="canonical" href="{base}{first}">
<script>
  var pages = {pages};
  try {{
    var page = pages[localStorage.getItem("fatoority-docs-language")];
    if (page) location.replace(page + location.hash);
  }} catch (error) {{}}
</script>"""


def split_page(template, targets):
    """Point the language links of docs/overrides/300.html at one page's versions."""
    marker = "<!-- split page head -->"
    if marker not in template:
        raise SystemExit("300.html has no place for the split page's head")
    text = template.replace(marker, SPLIT_HEAD.format(base=BASE, first=next(iter(targets.values())), pages=json.dumps(targets)))
    for slug in LANGUAGES:
        if slug in targets:
            text = text.replace(f'href="/{slug}/"', f'href="{targets[slug]}"')
        else:
            text = re.sub(rf'<a href="/{slug}/"><svg.*?</a>', "", text, flags=re.S)
    return text


def write_redirects():
    redirects = yaml.safe_load((ROOT / "docs/redirects.yml").read_text(encoding="utf-8"))
    pages = {old: MOVED.format(base=BASE, target=new) for old, new in redirects["moved"].items()}
    template = (SITE / "300.html").read_text(encoding="utf-8")
    (SITE / "300.html").unlink()
    for old, new in redirects["split"].items():
        targets = {slug: f"/{slug}/{new}" for slug in LANGUAGES if new in map(url, sources(slug))}
        pages[old] = split_page(template, targets)
    for old, text in pages.items():
        path = SITE / old / "index.html"
        if path.exists():
            raise SystemExit(f"redirect {old} would replace a page")
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")


def built(address, name="index.html"):
    return (SITE / address.removeprefix(f"{BASE}/") / name).read_text(encoding="utf-8")


def trim_sitemap(slug):
    """Leave out pages with `noindex`, and pages whose canonical is another language's."""
    path = SITE / slug / "sitemap.xml"
    keep = []
    for entry in re.findall(r"\s*<url>.*?</url>", path.read_text(encoding="utf-8"), re.S):
        address = re.search(r"<loc>(.*?)</loc>", entry)[1]
        page = built(address)
        if f'<link rel="canonical" href="{address}">' in page and 'content="noindex"' not in page:
            keep.append(entry)
    path.write_text('<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">'
                    + "".join(keep) + "\n</urlset>\n", encoding="utf-8")
    path.with_suffix(".xml.gz").unlink(missing_ok=True)


def write_llms():
    """llms.txt lists the pages for coding assistants (llmstxt.org), and llms-full.txt holds a language's main pages."""
    def entries(sitemap, short):
        for address in re.findall(r"<loc>(.*?)</loc>", (SITE / sitemap).read_text(encoding="utf-8")):
            page = built(address)
            title = html.unescape(re.search(r"<title>(.*?)</title>", page)[1])
            title = re.sub(rf" - (?:fatoority.*|{re.escape(short)})$", "", title)
            text = re.search(r'<meta name="description" content="(.*?)"', page)[1]
            yield f"- [{title}]({address}index.md): {html.unescape(text)}"

    about = ("> fatoority is an open-source SDK and command-line tool for ZATCA Phase 2 (Fatoora) e-invoicing in Saudi "
             "Arabia. It creates, signs, validates and submits invoices, and is not affiliated with ZATCA.\n")
    note = "The links open Markdown. Without `index.md` at the end, they open the web page.\n"
    for slug, entry in LANGUAGES.items():
        full = "\n---\n\n".join([f"# {entry['title']}: full documentation\n\n{about}",
                                *(built(f"{slug}/{url(page)}", "index.md") for page in main_pages(slug))])
        (SITE / slug / "llms-full.txt").write_text(full, encoding="utf-8")
        size = round(len(full.encode()) / 1000)
        (SITE / slug / "llms.txt").write_text("\n".join(
            [f"# {entry['title']}", "", about, note, "## Everything in one file", "",
             f"- [Full documentation]({BASE}/{slug}/llms-full.txt): The text of the guides and the reference, about {size} KB",
             "", "## Pages", "", *entries(f"{slug}/sitemap.xml", entry["short"])]) + "\n", encoding="utf-8")
    languages = [f"- [{entry['name']}]({BASE}/{slug}/llms.txt): {entry['description']}" for slug, entry in LANGUAGES.items()]
    (SITE / "llms.txt").write_text("\n".join(
        ["# fatoority", "", about, "Read the file for your language only.", "", "## Languages", "", *languages, "",
         "## Project", "", note, *entries("sitemap-root.xml", "")]) + "\n", encoding="utf-8")


def main_pages(slug):
    """A language's pages in the order of the menu, without the list of types and the older upgrade pages."""
    def targets(items):
        for item in items:
            for target in item.values():
                yield from targets(target) if isinstance(target, list) else [target]

    nav = yaml.safe_load((ROOT / "mkdocs.language.yml").read_text(encoding="utf-8"))["nav"]
    pages = [page for page in targets(nav) if page in sources(slug)]
    upgrades = [page for page in pages if page.startswith("upgrading/")]  # The newest is first.
    return [page for page in pages if page not in upgrades[1:]]


def write_sitemap():
    for slug in ("", *LANGUAGES):
        trim_sitemap(slug)
    (SITE / "sitemap.xml").replace(SITE / "sitemap-root.xml")
    entries = [f"{BASE}/sitemap-root.xml"] + [f"{BASE}/{slug}/sitemap.xml" for slug in LANGUAGES]
    (SITE / "sitemap.xml").write_text(
        '<?xml version="1.0" encoding="UTF-8"?>\n<sitemapindex xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n'
        + "".join(f"  <sitemap><loc>{entry}</loc></sitemap>\n" for entry in entries) + "</sitemapindex>\n")


# ---------------------------------------------------------------- Checking

def check_links():
    """Every internal link and anchor in the built site must resolve."""
    pages, problems = {}, []
    for path in SITE.rglob("*.html"):
        text = path.read_text(encoding="utf-8")
        pages["/" + path.relative_to(SITE).as_posix().removesuffix("index.html")] = text
    anchors = {}
    for page, text in pages.items():
        if page == "/404.html" or page.count("/") == 2 and page.endswith("404.html"):
            continue
        for link in set(re.findall(r'(?:href|src)="([^"]+)"', text)):
            link = urljoin(page, html.unescape(link).removeprefix(BASE))
            parts = urlsplit(link)
            if parts.scheme or parts.netloc:
                continue
            target = unquote(parts.path)
            if target not in pages:
                if not (SITE / target.lstrip("/")).is_file():
                    problems.append(f"{page}: broken link {link}")
                continue
            if parts.fragment and not parts.fragment.startswith("__"):
                if target not in anchors:
                    anchors[target] = set(re.findall(r'\bid="([^"]+)"', pages[target]))
                if html.escape(unquote(parts.fragment)) not in anchors[target]:
                    problems.append(f"{page}: no anchor {link}")
    return problems


def check_titles():
    """Search results need a short title that no other page has."""
    seen, problems = {}, []
    for sitemap in ("sitemap-root.xml", *(f"{slug}/sitemap.xml" for slug in LANGUAGES)):
        for address in re.findall(r"<loc>(.*?)</loc>", (SITE / sitemap).read_text(encoding="utf-8")):
            title = html.unescape(re.search(r"<title>(.*?)</title>", built(address))[1])
            if len(title) > 60:
                problems.append(f"{address}: the title has {len(title)} characters, more than 60: {title}")
            if title in seen:
                problems.append(f"{address}: same title as {seen[title]}: {title}")
            seen[title] = address
    return problems


def check_markdown():
    """The Markdown copies must hold plain Markdown, and links that work."""
    problems = []
    for path in SITE.rglob("index.md"):
        text = path.read_text(encoding="utf-8")
        page = "/" + path.relative_to(SITE).as_posix()
        for link in set(re.findall(rf"\]\({BASE}(/[^)\s#]*)", text)):
            target = SITE / link.lstrip("/")
            if not target.is_file() and not (target / "index.html").is_file():
                problems.append(f"{page}: broken link {link}")
        if left := leftover(text):
            problems.append(f"{page}: not plain Markdown: {left}")
        if "\n\nSource: " not in text:
            problems.append(f"{page}: no title")
    return problems


NAMES = {"python": r"\bPython\b|\bPyPI\b|\bpip\b", "javascript": r"JavaScript|TypeScript|Node\.js|\bnpm\b",
         "csharp": r"C#|\.NET\b|NuGet", "kotlin": r"\bKotlin\b", "java": r"\bJava\b",
         "dart": r"\bDart\b|\bFlutter\b", "rust": r"\bRust\b|\bCargo\b", "c": r"\bC\+\+|\bC (?:API|binding|facade)"}


def check_languages():
    """No page may talk about another language."""
    problems = []
    for slug in LANGUAGES:
        same = {"kotlin": {"kotlin", "java"}, "java": {"kotlin", "java"}, "cli": {"cli", "rust"}}.get(slug, {slug})
        for path in (SITE / slug).rglob("*.html"):
            match = re.search(r'<article class="md-content__inner.*?</article>', path.read_text(encoding="utf-8"), re.S)
            if not match:
                continue
            text = html.unescape(re.sub(r"<[^>]+>", "", match[0]))
            for phrase in CONFIG["allowed_mentions"]:
                text = text.replace(phrase, "")
            for other, pattern in NAMES.items():
                found = None if other in same else re.search(rf".{{0,40}}(?:{pattern}).{{0,40}}", text)
                if found:
                    problems.append(f"{path.relative_to(SITE).parent}: mentions {other}: {found[0].strip()}")
    return problems


def serve(port):
    class Handler(SimpleHTTPRequestHandler):
        def log_message(self, *args):
            pass

        def send_error(self, code, *args):
            page = SITE / "404.html"
            if code != 404 or not page.is_file():
                return super().send_error(code, *args)
            body = page.read_bytes()
            self.send_response(404)
            self.send_header("Content-Type", "text/html; charset=utf-8")
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)

    print(f"http://localhost:{port}/", flush=True)
    ThreadingHTTPServer(("127.0.0.1", port), partial(Handler, directory=SITE)).serve_forever()


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--lang", action="append", choices=list(LANGUAGES), help="Rebuild only this language, without checks")
    parser.add_argument("--serve", action="store_true", help="Serve site/ when the build is done")
    parser.add_argument("--port", type=int, default=8000)
    args = parser.parse_args()
    failed = build(args.lang or list(LANGUAGES), root=not args.lang)
    if not failed and not args.lang:
        write_redirects()
        write_sitemap()
        write_llms()
        failed = check_links() + check_markdown() + check_titles() + check_languages()
    if failed:
        print("\n".join(failed), file=sys.stderr)
        print(f"{len(failed)} problems", file=sys.stderr)
        return 1
    print(f"Built {', '.join(args.lang or ['root', *LANGUAGES])} in site/")
    if args.serve:
        serve(args.port)
    return 0


if __name__ == "__main__":
    sys.exit(main())
