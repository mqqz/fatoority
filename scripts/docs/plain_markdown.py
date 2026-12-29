"""Turn a page's MkDocs Markdown into Markdown that any reader understands.

Standard library only, so scripts/tests can run without MkDocs.
"""
import html
import re
from itertools import groupby

FENCE = re.compile(r"^\s*(`{3,}|~{3,})")
# A content tab, or an open or collapsed note. Its body is indented by four spaces.
BLOCK = re.compile(r'^(\s*)(?:===|!!!|\?\?\?\+?)(?: +(\w+))?(?: +"([^"]+)")?\s*$')
CODE = re.compile(r"(`+)(?:(?!\n[ \t]*\n).)+?(?<!`)\1(?!`)", re.S)
TAG = re.compile(r'</?(?:div|span)\b[^>]*>|<a id="[^"]*"></a>|<!--.*?-->', re.S)
ATTRIBUTES = re.compile(r"[ \t]*\{:?[ \t]*[.#][\w-][^{}\n]*\}")
LINK = re.compile(r"(\]\()([^)\s]+)")
LEFTOVER = re.compile(r'\{[{%].*|</?[a-z]+[ >].*|^ *(?:===|!!!|\?\?\?) .*|\]\((?!https?:|mailto:).*', re.M)


def plain(text, link):
    """Convert the text; `link` maps the target of each link to its full address."""
    parts = [part if code else _prose(part, link) for code, part in _parts("\n".join(_open_blocks(text.split("\n"))))]
    return re.sub(r"\n{3,}", "\n\n", "\n".join(parts)).strip() + "\n"


def leftover(text):
    """The first thing in converted text that is not plain Markdown."""
    if included := re.search(r'^\s*-+8<-+ .*', text, re.M):
        return included[0]
    found = LEFTOVER.search("\n".join(CODE.sub("", part) for code, part in _parts(text) if not code))
    return found and found[0]


def _in_code(lines):
    """For each line, whether it belongs to a fenced code block."""
    result, fence = [], None
    for line in lines:
        mark = FENCE.match(line)
        result.append(fence is not None or mark is not None)
        if mark and fence is None:
            fence = mark[1]
        elif mark and mark[1].startswith(fence) and line.strip() == mark[1]:
            fence = None
    return result


def _parts(text):
    """Split the text into prose and code blocks: `(is_code, text)`."""
    lines = text.split("\n")
    for code, group in groupby(zip(lines, _in_code(lines)), key=lambda pair: pair[1]):
        yield code, "\n".join(line for line, _ in group)


def _open_blocks(lines):
    """Replace each tab or note by its title in bold and its content."""
    result, index, code = [], 0, _in_code(lines)
    while index < len(lines):
        line = lines[index]
        block = None if code[index] else BLOCK.match(line)
        index += 1
        if not block or not (block[2] or block[3]):
            result.append(line)
            continue
        indent, body = block[1], []
        while index < len(lines) and (not lines[index].strip() or lines[index].startswith(indent + "    ")):
            body.append(indent + lines[index][len(indent) + 4:] if lines[index].strip() else "")
            index += 1
        result += [f"{indent}**{block[3] or block[2].capitalize()}**", "", *_open_blocks(body), ""]
    return result


def _prose(text, link):
    # Code in a table cell that holds a pipe is written as HTML.
    text = re.sub(r"<code>(.*?)</code>", lambda m: "`" + html.unescape(m[1]).replace("|", r"\|") + "`", text)
    # Only the text between code spans has tags, attributes and links.
    result, position = [], 0
    for code in CODE.finditer(text):
        result += [_markup(text[position:code.start()], link), code[0]]
        position = code.end()
    return "".join([*result, _markup(text[position:], link)])


def _markup(text, link):
    text = ATTRIBUTES.sub("", TAG.sub("", text)).replace("<br>", " ")
    return LINK.sub(lambda m: m[1] + link(m[2]), text)
