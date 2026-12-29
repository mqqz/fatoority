"""MkDocs hooks that turn the shared pages into one language's site.

FATOORITY_DOCS_LANG selects the language. Shared pages keep a `=== "Python"` tab
per language; the build keeps only the current one, so no page shows code or
prose for another language. See docs/contributing.md.
"""
import html
import os
import re
import sys
from pathlib import Path

import jinja2
from mkdocs.exceptions import PluginError
from mkdocs.structure.files import File, InclusionLevel
from mkdocs.utils import get_relative_url

sys.path.insert(0, str(Path(__file__).parent))
import api_reference  # noqa: E402
import markdown_copies  # noqa: E402
from languages import LANGUAGES, ROOT, VERSION, sources, spell, url  # noqa: E402

SLUG = os.environ.get("FATOORITY_DOCS_LANG", "python")
LANGUAGE = LANGUAGES[SLUG]
LABELS = {label: slug for slug, entry in LANGUAGES.items() for label in entry["tabs"]}
OTHER = "Other languages"  # Tab used when the current language has none of its own.
SITE = "https://docs.fatoority.com/"
LINKS = api_reference.inventory(SLUG)


# ---------------------------------------------------------------- Site structure

def on_config(config):
    config.site_name = f"fatoority for {LANGUAGE['short']}" if SLUG != "cli" else "fatoority CLI"
    config.site_url = f"{SITE}{SLUG}/"
    config.site_dir = str(ROOT / "site" / SLUG)
    config.nav = _prune(config.nav, sources(SLUG))
    return config


def _prune(items, pages):
    """Drop entries this language has no page for, then sections left empty."""
    kept = []
    for item in items:
        (title, target), = item.items()
        if isinstance(target, list):
            target = _prune(target, pages)
            if target:
                kept.append({title: target})
        elif target == "reference/api/index.md":
            if SLUG in api_reference.READERS:
                kept.append({title: target})
            elif "api" in LANGUAGE:
                kept.append({title: LANGUAGE["api"]})
        elif target in pages:
            kept.append({title: target})
    return kept


def on_files(files, config):
    for file in list(files.documentation_pages()):
        files.remove(file)
    for page, folder in sources(SLUG).items():
        files.append(File(page, str(folder), config.site_dir, config.use_directory_urls))
    if SLUG in api_reference.READERS:
        for page, content in api_reference.pages(SLUG, LANGUAGE["fence"], LANGUAGE["short"]):
            file = File.generated(config, page, content=content)
            if not page.endswith("index.md"):
                file.inclusion = InclusionLevel.NOT_IN_NAV
            files.append(file)
    return files


# ---------------------------------------------------------------- Markdown

TAB = re.compile(r'^(\s*)=== "([^"]+)"\s*$')
FENCE = re.compile(r"^\s*(`{3,}|~{3,})")
# Jinja removes the line break after a tag (trim_blocks), so text before a closing tag joins the next line.
GLUED = re.compile(r"^.*[^\s}]\{% end(?:if|for) %\}\n(?=\s*[^\s{])", re.M)


def on_page_markdown(markdown, page, config, files):
    where = page.file.src_uri
    if where.startswith("reference/api/"):
        markdown_copies.write(markdown, page, config)
        return markdown
    text = "\n".join(_select(markdown.split("\n"), where))
    if glued := GLUED.search(text):
        raise PluginError(f"{SLUG}: {where}: put the tags of this line on lines of their own, or the next line runs into it: {glued[0].strip()[:100]}")
    environment = jinja2.Environment(undefined=jinja2.StrictUndefined, trim_blocks=True, lstrip_blocks=True)
    environment.globals.update(recipe=_recipe, run=_run, quickstart=_quickstart, snippet=_snippet,
        language=LANGUAGE["short"], in_language=f" in {LANGUAGE['short']}" if SLUG != "cli" else " from the Command Line", lang=LANGUAGE, slug=SLUG,
        journey=LANGUAGE.get("journey", {}).get("run"), journey_submit=LANGUAGE.get("journey", {}).get("submit"), version=VERSION, repo=config.repo_url,
        example=_example, common_errors=_common_errors, files=_files, api=_api, name=lambda value: spell(value, LANGUAGE["methods"]),
        exists=lambda target: target in sources(SLUG))
    try:
        for key in ("title", "description"):
            if key in page.meta:
                page.meta[key] = environment.from_string(str(page.meta[key])).render()
        text = environment.from_string(text).render()
    except (jinja2.TemplateError, LookupError) as error:
        raise PluginError(f"{SLUG}: {where}: {error}") from error
    markdown_copies.write(text, page, config)
    return text


def _select(lines, where):
    """Replace each group of language tabs by the current language's content."""
    result, index, fence = [], 0, None
    while index < len(lines):
        line = lines[index]
        mark = FENCE.match(line)
        if mark and fence is None:
            fence = mark[1]
        elif mark and mark[1].startswith(fence) and line.strip() == mark[1]:
            fence = None
        tab = TAB.match(line) if fence is None else None
        if not tab:
            result.append(line)
            index += 1
            continue
        indent, tabs = tab[1], []
        while index < len(lines) and (match := TAB.match(lines[index])) and match[1] == indent:
            index += 1
            body = []
            while index < len(lines) and (not lines[index].strip() or lines[index].startswith(indent + "    ")):
                body.append(lines[index])
                index += 1
            tabs.append((match[2], body))
        languages = [_tab_languages(label) for label, _ in tabs]
        if not any(languages):
            for label, body in tabs:  # An ordinary choice, such as Bash or PowerShell.
                result += [f'{indent}=== "{label}"', *_select(body, where)]
            continue
        if not all(languages):
            raise PluginError(f"{where}: a tab group mixes languages and other labels: {[t[0] for t in tabs]}")
        chosen = next((body for (_, body), names in zip(tabs, languages) if SLUG in names), None)
        if chosen is None:
            chosen = next((body for label, body in tabs if label == OTHER), None)
        if chosen is None:
            raise PluginError(f"{where}: no {LANGUAGE['short']} tab in the group {[t[0] for t in tabs]}")
        result += [*_select([line[4:] if line.strip() else line for line in chosen], where), ""]
    return result


def _common_errors():
    """The first rows of the troubleshooting page's setup table, with links that work from the home page."""
    where = "guides/troubleshooting.md"
    text = (sources(SLUG)[where] / where).read_text(encoding="utf-8")
    section = text.split("## Install and setup\n", 1)[1].split("\n## ", 1)[0]
    table = [line for line in _select(section.split("\n"), where) if line.startswith("|")]
    return re.sub(r"\]\((?!https?:)(\.\./)?", lambda m: "](" if m[1] else "](guides/", "\n".join(table[:6]))


def _tab_languages(label):
    if label == OTHER:
        return {None}
    names = [part.strip() for part in label.split(",")]
    known = [LABELS[name] for name in names if name in LABELS]
    if known and len(known) != len(names):
        raise PluginError(f"unknown language in tab label {label!r}")
    return set(known)


def _example(name, args="", output=None):
    """Where to save an example, its code, and how to run it."""
    fence = LANGUAGE["example"].get("fence", LANGUAGE["fence"])
    return _program(_path(name), LANGUAGE["example"]["save"].format(name=name), _run(name, args), fence, output)


def _quickstart():
    """The first program, with its output."""
    setup = LANGUAGE["quickstart"]
    return _program(setup["path"], setup["save"], setup["run"], LANGUAGE["fence"], "\n".join([
        "Net: 100 SAR, VAT: 15 SAR, payable: 115 SAR",
        "Invoice hash: 2F8o6QJsKIIA4rfVz8negGoDCr5FYgZh6A1rUAxIl5o=",
        "QR payload: AQ1FeGFtcGxlIFN0b3JlAg8zOTk5OTk5...",
        "Local ZATCA validation: passed",
        "Saved signed.xml"]))


def _program(path, save, run, fence, output):
    link = f"/{path.removeprefix('docs/')}" if path.startswith("docs/") else f"https://github.com/mqqz/fatoority/blob/main/{path}"
    parts = [f"Save this file, or [download it]({link}):",
             f'```{fence} title="{save}"\n--8<-- "{path}"\n```', f"Run it:\n\n```sh\n{run}\n```"]
    if output:
        parts.append(f"You should see:\n\n```text\n{output}\n```")
    return "\n\n".join(parts)


def _path(name):
    return LANGUAGE["example"]["path"].format(name=name)


def _run(name, args=""):
    """The command that runs a saved example."""
    setup = LANGUAGE["example"]
    args = " ".join(filter(None, (setup.get("inputs", {}).get(name, ""), args)))
    return setup["run"].format(name=name) + (setup["args"].format(args=args) if args else "")


def _snippet(name, section):
    """One marked section of an example file."""
    path = _path(name)
    if f"[start:{section}]" not in (ROOT / path).read_text():
        raise LookupError(f"{path} has no section {section!r}")
    fence = LANGUAGE["example"].get("fence", LANGUAGE["fence"])
    return f'```{fence}\n--8<-- "{path}:{section}"\n```'


def _recipe(section):
    return _snippet("recipes", section)


def _files(*names):
    """Commands that download sample files into the project folder."""
    return "```sh\n" + "\n".join(f"curl -O {SITE}assets/examples/{name}" for name in names) + "\n```"


def _api(name, **spellings):
    """An API name in this language's spelling, checked against the package.

    `api("InvoiceSigner.from_pem")` gives `InvoiceSigner.fromPem` in JavaScript and
    `fatoora_invoice_signer_from_pem` in C. Pass a keyword where a language differs.
    """
    text = spellings.get(SLUG)
    if text is None:
        owner, _, member = name.rpartition(".")
        if SLUG == "c":
            snake = re.sub(r"(?<=[a-z0-9])(?=[A-Z])", "_", owner or name).lower()
            text = f"fatoora_{snake}_{member}" if owner else f"Fatoora{name}"
        else:
            text = (owner + ("::" if SLUG == "rust" else ".") if owner else "") + \
                (spell(member, LANGUAGE["methods"]) if owner else name)
    # The Dart inventory has no enum constants, so check only their type.
    known = text.partition(".")[0] if SLUG == "dart" and spellings.get(SLUG) else text
    if LINKS and SLUG != "cli" and known.replace("::", ".") not in LINKS:
        raise LookupError(f"api({name!r}): the {LANGUAGE['short']} package has no `{text}`")
    return f"`{text}`"


# ---------------------------------------------------------------- Links from code to the API reference

def _member_links():
    """Member names that belong to one type only, so they are safe to link alone."""
    owners = {}
    for name, target in LINKS.items():
        if "." in name:
            owners.setdefault(name.rpartition(".")[2], []).append(target)
    return {name: targets[0] for name, targets in owners.items()
            if len(targets) == 1 and re.search(r"[a-z0-9]_[a-z]|[a-z][A-Z]", name)}


MEMBERS = _member_links()
# Names that also mean something else in ordinary text or code.
AMBIGUOUS = {"Error", "Result", "Certificate" if SLUG == "csharp" else "", "Xml" if SLUG in ("python", "rust") else ""}
NAME = re.compile(r"[A-Za-z_]\w*(?:(?:\.|::)[A-Za-z_]\w*)*")
CODE_SPAN = re.compile(r'<span class="(n[a-z]?|k[a-z]?)">(\w+)</span>')


def on_page_content(content, page, config, files):
    if not LINKS:
        return content

    def anchor(target, text):
        if not target.startswith("http"):
            if target.partition("#")[0] == page.url:
                return text
            target = get_relative_url(target, page.url)
        return f'<a class="api-link" href="{html.escape(target)}">{text}</a>'

    def inline(match):
        name = match[0]
        parts = re.split(r"\.|::", name)
        dotted = ".".join(parts)
        if dotted in LINKS and dotted not in AMBIGUOUS:
            return anchor(LINKS[dotted], name)
        for size in range(len(parts) - 1, 0, -1):
            head = ".".join(parts[:size])
            if head in LINKS and head not in AMBIGUOUS:
                separator = "::" if "::" in name else "."
                shown = separator.join(parts[:size])
                return anchor(LINKS[head], shown) + name[len(shown):]
        if len(parts) == 1 and name in MEMBERS:
            return anchor(MEMBERS[name], name)
        return name

    def block(match):
        name = match[2]
        if name not in LINKS or name in AMBIGUOUS:
            return match[0]
        return f'<span class="{match[1]}">{anchor(LINKS[name], name)}</span>'

    result, stack = [], []
    for part in re.split(r"(<[^>]+>)", content):
        tag = re.match(r"<(/?)(\w+)", part)
        if tag and tag[2] in ("a", "h1", "h2", "h3", "h4", "h5", "h6", "pre", "code"):
            if tag[1]:
                while stack and stack.pop() != tag[2]:
                    pass
            else:
                stack.append(tag[2])
        elif not tag and stack[-1:] == ["code"] and len(stack) == 1:
            part = NAME.sub(inline, part)
        result.append(part)
    content = "".join(result)
    return re.sub(r"<pre>.*?</pre>", lambda m: CODE_SPAN.sub(block, m[0]), content, flags=re.S)


# ---------------------------------------------------------------- Templates

def on_page_context(context, page, config, nav):
    source = page.file.src_uri
    if page.meta.get("canonical"):
        page.canonical_url = f"{SITE}{page.meta['canonical']}/{page.url}"
    choices = []
    for slug, entry in LANGUAGES.items():
        same = source in sources(slug)
        if source.startswith("reference/api/") and slug in api_reference.READERS:
            # A type can be part of another type's page there, so take its address from the inventory.
            path = api_reference.inventory(slug).get(Path(source).stem, "reference/api/")
        else:
            path = url(source) if same else ""
        choices.append({"slug": slug, "name": entry["name"], "icon": entry["icon"], "url": f"/{slug}/{path}", "current": slug == SLUG})
    # Type pages are not in the nav, so show the reader their list of types there.
    if source.startswith("reference/api/"):
        global API_INDEX
        API_INDEX = next(item for item in nav.pages if item.file.src_uri == "reference/api/index.md")
        API_INDEX.active = True
    context["docs_languages"] = choices
    context["docs_language"] = {**LANGUAGE, "slug": SLUG}
    return context



def on_post_page(output, page, config):
    if page.file.src_uri.startswith("reference/api/"):
        API_INDEX.active = False
        output = output.replace('<a href="../" class="md-nav__link">', '<a href="../" class="md-nav__link md-nav__link--active">')
    return output
