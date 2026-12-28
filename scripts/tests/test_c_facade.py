"""Constructor and declaration coverage for the public C facade."""
import importlib.util
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
SPEC = importlib.util.spec_from_file_location("generate_c_facade", Path(__file__).resolve().parents[1] / "generate_c_facade.py")
MODULE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)


class FacadeDeclarations(unittest.TestCase):
    def generate(self, declaration, deprecated={}, unreplaced={}):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            headers = root / "bindings/c/generated"
            headers.mkdir(parents=True)
            (root / "scripts").mkdir()
            (root / "scripts/c_facade_runtime.c").write_text("")
            (headers / "Example.h").write_text("typedef struct Example Example;\n" + declaration + "\n")
            with patch.object(MODULE, "ROOT", root), \
                    patch.object(MODULE.deprecations, "DEPRECATED", deprecated), \
                    patch.object(MODULE.deprecations, "UNREPLACED", unreplaced):
                return MODULE.generate()

    def test_infallible_pointer_constructor_is_exposed(self):
        files, count = self.generate("Example* fatoora_Example_new(void);")
        self.assertEqual(count, 1)
        self.assertIn("fatoora_example_new(FatooraExample **out", files["fatoora.h"])
        self.assertIn("fatoora_Example_new()", files["fatoora.c"])

    def test_optional_string_leaves_null_output_for_none(self):
        files, count = self.generate(
            "typedef struct fatoora_Example_name_result { bool is_ok;} fatoora_Example_name_result;\n"
            "fatoora_Example_name_result fatoora_Example_name(const Example* self, DiplomatWrite* write);")
        self.assertEqual(count, 1)
        self.assertIn("fatoora_example_name(const FatooraExample *self,\n    char **out,\n    FatooraError **error);",
                      files["fatoora.h"])
        self.assertNotIn("has_value", files["fatoora.h"])
        self.assertIn("    if (!result.is_ok) {\n        free(write.buf);\n        return FATOORA_OK;\n    }\n"
                      "    return fatoora_private_finish(&write, out, error);", files["fatoora.c"])

    def test_unrecognized_declarations_fail_instead_of_disappearing(self):
        with self.assertRaisesRegex(ValueError, "Unsupported function declaration"):
            self.generate("const Example* fatoora_Example_new(void);")

    def test_deprecated_functions_name_their_replacement(self):
        declaration = ("typedef struct fatoora_Example_name_result { bool is_ok;} fatoora_Example_name_result;\n"
                       "fatoora_Example_name_result fatoora_Example_name(const Example* self, DiplomatWrite* write);")
        files, _ = self.generate(declaration, deprecated={("Example", "name"): "title"})
        self.assertIn("/* Deprecated: renamed to fatoora_example_title. */\nFatooraStatus fatoora_example_name(",
                      files["fatoora.h"])
        files, _ = self.generate(declaration, unreplaced={("Example", "name"): "Read the title."})
        self.assertIn("/* Deprecated: Read the title. */\nFatooraStatus fatoora_example_name(", files["fatoora.h"])

    def test_a_deprecation_without_its_function_fails(self):
        with self.assertRaisesRegex(SystemExit, "match nothing"):
            self.generate("Example* fatoora_Example_new(void);", unreplaced={("Example", "gone"): "Remove the call."})


if __name__ == "__main__":
    unittest.main()
