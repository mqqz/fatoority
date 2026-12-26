"""The documentation languages and the pages each one has."""
from functools import cache
from pathlib import Path

import yaml
from mkdocs.utils.meta import get_data

ROOT = Path(__file__).resolve().parents[2]
SHARED = ROOT / "docs/sdk"
CONFIG = yaml.safe_load((ROOT / "docs/languages.yml").read_text(encoding="utf-8"))
LANGUAGES = CONFIG["languages"]
VERSION = CONFIG["version"]
for _slug, _entry in LANGUAGES.items():
    _entry["slug"] = _slug
    _entry.setdefault("short", _entry["name"])


@cache
def sources(slug):
    """Map each page path to its source folder; later overlays win."""
    folders = [SHARED] + [ROOT / "docs/languages" / name for name in LANGUAGES[slug]["overlays"]]
    pages = {}
    for folder in folders:
        for path in sorted(folder.rglob("*.md")):
            meta = get_data(path.read_text(encoding="utf-8"))[1]
            if slug in meta.get("languages", LANGUAGES):
                pages[path.relative_to(folder).as_posix()] = folder
    return pages


def url(page):
    """`guides/csr.md` -> `guides/csr/`."""
    if page == "index.md":
        return ""
    return page.removesuffix("index.md") if page.endswith("/index.md") else page.removesuffix(".md") + "/"


def spell(name, style):
    """Spell a snake_case name the way a language does."""
    if style in ("snake", "c"):
        return name
    head, *rest = name.split("_")
    camel = head + "".join(part.title() for part in rest)
    return camel[0].upper() + camel[1:] if style == "pascal" else camel
