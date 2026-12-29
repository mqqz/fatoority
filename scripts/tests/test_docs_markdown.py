from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "docs"))
from plain_markdown import leftover, plain  # noqa: E402


def convert(text):
    return plain(text, lambda link: link if link.startswith("https:") else f"https://example.com/{link}")


class PlainMarkdown(unittest.TestCase):
    def test_tabs_and_notes_become_titles(self):
        self.assertEqual(
            convert('=== "Linux"\n\n    ```sh\n    ls\n    ```\n\n=== "Windows"\n\n    Run `dir`.\n\n'
                    '!!! warning "Keep it"\n    Safe.\n\nAfter.\n\n??? note\n\n    More.\n'),
            "**Linux**\n\n```sh\nls\n```\n\n**Windows**\n\nRun `dir`.\n\n**Keep it**\n\nSafe.\n\nAfter.\n\n**Note**\n\nMore.\n")

    def test_a_tab_inside_a_list_or_another_tab(self):
        self.assertEqual(convert('1. One\n\n    === "A"\n\n        === "B"\n\n            Text\n\n2. Two\n'),
                         "1. One\n\n    **A**\n\n    **B**\n\n    Text\n\n2. Two\n")

    def test_code_is_not_changed(self):
        code = '```py title="a.py"\n=== "Tab"\n!!! note\n    [x](y.md){ .z }\n<div>\n```\n\nA `Vec<String>` and `[a](b){ #c }`.\n'
        self.assertEqual(convert(code), code)

    def test_code_that_continues_on_the_next_line(self):
        self.assertEqual(convert("Call `a <div>\nb` or [`c`](c.md).\n"), "Call `a <div>\nb` or [`c`](https://example.com/c.md).\n")

    def test_html_and_attributes_are_removed(self):
        self.assertEqual(convert('<div class="x" markdown>\n\n## Save { #save }\n\n<a id="old"></a>\n[Go](a.md){ .button }\n\n</div>\n'),
                         "## Save\n\n[Go](https://example.com/a.md)\n")
        self.assertEqual(convert('| <span id="a"></span><code>a &#124; List&lt;b&gt;</code><br>Text |\n'), "| `a \\| List<b>` Text |\n")

    def test_leftover_finds_what_was_not_converted(self):
        for text in ("{{ name }}", "{% if x %}", '--8<-- "a.py"', '```\n--8<-- "a.py"\n```', "<br> x", '=== "Tab"', "[a](b.md)"):
            self.assertTrue(leftover(text), text)
        self.assertIsNone(leftover("`{{ name }}` and `Vec<u8>` in [a](https://example.com/)\n\n```\n<div>\n```\n"))


if __name__ == "__main__":
    unittest.main()
