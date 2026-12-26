"""Give the root site the language list its templates and landing page use."""
import sys
from html import escape
from pathlib import Path

import material

sys.path.insert(0, str(Path(__file__).parent))
from languages import LANGUAGES  # noqa: E402


def on_page_context(context, page, config, nav):
    context["docs_languages"] = [{"slug": slug, "name": entry["name"], "icon": entry["icon"], "url": f"/{slug}/", "current": False}
                                 for slug, entry in LANGUAGES.items()]
    return context


def on_page_markdown(markdown, page, config, files):
    if page.file.src_uri != "index.md":
        return markdown
    icons = Path(material.__file__).parent / "templates/.icons"
    cards = "\n".join(
        f'<a href="/{slug}/">{(icons / entry["icon"]).with_suffix(".svg").read_text()}'
        f'<span><strong>{escape(entry["name"])}</strong><small>{escape(entry["card"])}</small></span></a>'
        for slug, entry in LANGUAGES.items())
    return markdown.replace("{{ language_cards }}", cards)
