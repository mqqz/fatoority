"""Give the root site the language list its templates and landing page use."""
import sys
from html import escape
from pathlib import Path

import material

sys.path.insert(0, str(Path(__file__).parent))
from languages import LANGUAGES  # noqa: E402


def language_cards():
    icons = Path(material.__file__).parent / "templates/.icons"
    return "\n".join(
        f'<a href="/{slug}/">{(icons / entry["icon"]).with_suffix(".svg").read_text()}'
        f'<span><strong>{escape(entry["name"])}</strong><small>{escape(entry["card"])}</small></span></a>'
        for slug, entry in LANGUAGES.items())


def on_env(env, config, files):
    # Globals, because 300.html and 404.html are not pages and get no page context.
    env.globals["docs_languages"] = [{"slug": slug, "name": entry["name"], "icon": entry["icon"], "url": f"/{slug}/", "current": False}
                                     for slug, entry in LANGUAGES.items()]
    env.globals["language_cards"] = language_cards()
    return env


def on_page_markdown(markdown, page, config, files):
    if page.file.src_uri != "index.md":
        return markdown
    return markdown.replace("{{ language_cards }}", language_cards())
