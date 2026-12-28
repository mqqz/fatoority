"""Deprecated Rust code says that it goes before 1.0; see docs/contributing.md."""
from pathlib import Path
import re
import unittest

ROOT = Path(__file__).resolve().parents[2]
MARKER = "COMPAT" + "(1.0): "
ITEM = re.compile(r"\s*(?:pub(?:\([^)]*\))? )?(?:(?:const|async|unsafe) )*(?:fn|struct|enum|trait|type|const|static|mod|use) ")


def unmarked(source):
    """The lines of `#[deprecated]` without a marker. One marker is enough for items in a row."""
    result, marked, deprecated = [], False, False
    for number, line in enumerate(source.splitlines(), 1):
        if line.lstrip().startswith("// " + MARKER):
            marked = True
        elif re.match(r"\s*#\[(?:deprecated|cfg_attr\(.*\bdeprecated)\b", line):
            deprecated = True
            if not marked:
                result.append(number)
        elif ITEM.match(line):
            marked, deprecated = marked and deprecated, False
    return result


class CompatMarkers(unittest.TestCase):
    def test_deprecated_rust_items_are_marked(self):
        found = [f"{path.relative_to(ROOT)}:{line}"
                 for crate in ("fatoora-core", "fatoora-ffi", "fatoora-cli")
                 for path in sorted((ROOT / crate / "src").rglob("*.rs"))
                 for line in unmarked(path.read_text(encoding="utf-8"))]
        self.assertEqual(found, [], f"Write a comment `// {MARKER}...` above the documentation of these items")

    def test_a_marker_covers_only_the_deprecated_items_that_follow_it(self):
        old = "/// Old.\n#[deprecated(\n    note = \"x\"\n)]\npub fn old() {\n}\n"
        marker = f"// {MARKER}callers of 0.8 use it; remove it.\n"
        self.assertEqual(unmarked(old), [2])
        self.assertEqual(unmarked("#[cfg_attr(not(test), deprecated)]\nfn old() {}\n"), [1])
        self.assertEqual(unmarked(marker + old + old), [])
        self.assertEqual(unmarked(marker + old + "pub const fn new() {}\n" + old), [10])
        self.assertEqual(unmarked(marker + "struct Old;\n" + old), [4])


if __name__ == "__main__":
    unittest.main()
