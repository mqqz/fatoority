"""Write a Markdown copy of each page, index.md beside its index.html, for AI tools."""
import re
from pathlib import Path

import markdown

from languages import absolute
from plain_markdown import plain


def write(text, page, config):
    """`text` is the page after its templates and language tabs are resolved."""
    snippets = markdown.Markdown(extensions=["pymdownx.snippets"],
                                 extension_configs={"pymdownx.snippets": config.mdx_configs["pymdownx.snippets"]})
    text = "\n".join(snippets.preprocessors["snippet"].run(text.split("\n")))
    text = plain(text, lambda link: absolute(link, page.file.src_uri, config.site_url))
    text = re.sub(r"^# .+$", lambda heading: f"{heading[0]}\n\nSource: {config.site_url}{page.url}", text, count=1, flags=re.M)
    path = Path(config.site_dir, page.url, "index.md")
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8")
