"""Give the root site the language list its templates and landing page use."""
import re
import sys
from html import escape
from pathlib import Path

import material
from mkdocs.exceptions import PluginError

sys.path.insert(0, str(Path(__file__).parent))
import markdown_copies  # noqa: E402
from languages import LANGUAGES  # noqa: E402

# Notes for maintainers. Readers can open them, but they stay out of search engines, the
# sitemap and llms.txt. Any page can also set `noindex: true` in its front matter.
INTERNAL = (
    "development/developer-experience.md",
    "development/http-client.md",
    "development/invoice-hash-evidence.md",
    "development/releases.md",
)


def language_cards():
    icons = Path(material.__file__).parent / "templates/.icons"
    return "\n".join(
        f'<a href="/{slug}/">{(icons / entry["icon"]).with_suffix(".svg").read_text()}'
        f'<span><strong>{escape(entry["name"])}</strong><small>{escape(entry["card"])}</small></span></a>'
        for slug, entry in LANGUAGES.items())


def on_files(files, config):
    if missing := [page for page in INTERNAL if not files.get_file_from_path(page)]:
        raise PluginError(f"INTERNAL in scripts/docs/root_hooks.py names pages that are gone: {', '.join(missing)}")


def on_env(env, config, files):
    # Globals, because 300.html and 404.html are not pages and get no page context.
    env.globals["docs_languages"] = [{"slug": slug, "name": entry["name"], "icon": entry["icon"], "url": f"/{slug}/", "current": False}
                                     for slug, entry in LANGUAGES.items()]
    env.globals["language_cards"] = language_cards()
    return env


def on_page_markdown(markdown, page, config, files):
    if page.file.src_uri in INTERNAL:
        page.meta["noindex"] = True
    # Questions on the page, written as `**Question?** Answer`, also go into its structured data.
    page.meta["faq"] = [(question, plain_text(answer)) for question, answer in
                        re.findall(r"^\*\*([^*\n]+\?)\*\* (.+?)(?=\n\s*\n|\Z)", markdown, re.M | re.S)]
    cards = "\n".join(f'- [{entry["name"]}](/{slug}/): {entry["card"]}' for slug, entry in LANGUAGES.items())
    markdown_copies.write(markdown.replace("{{ language_cards }}", cards), page, config)
    return markdown.replace("{{ language_cards }}", language_cards())


def plain_text(markdown):
    return " ".join(re.sub(r"\[([^]]+)\]\([^)]+\)|`", r"\1", markdown).split())
