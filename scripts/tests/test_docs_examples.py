import importlib.util
import io
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path
import sys
import tempfile
import unittest
from unittest import mock

import tomllib

SCRIPT = Path(__file__).resolve().parents[1] / "check_docs_examples.py"


def load():
    """A fresh module: --local changes its globals."""
    spec = importlib.util.spec_from_file_location("check_docs_examples", SCRIPT)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


class LocalPackages(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.workdir = Path(temporary.name)
        self.examples = load()

    def test_published_packages_skip_what_they_do_not_have(self):
        self.examples.VERSION = "0.8.0"
        self.examples.SINCE = {"later": "0.10.0"}
        self.assertFalse(self.examples.released("later"))
        self.assertTrue(self.examples.released("other"))

    def test_local_packages_skip_nothing(self):
        self.examples.SINCE = {"later": "99.0.0"}
        self.examples.use_checkout(self.workdir)
        self.assertTrue(self.examples.released("later"))
        manifest = tomllib.loads((self.examples.ROOT / "fatoora-core/Cargo.toml").read_text())
        self.assertEqual(self.examples.VERSION, manifest["package"]["version"])

    def main(self, *arguments):
        with mock.patch.object(sys, "argv", ["check_docs_examples.py", *map(str, arguments)]), \
                redirect_stdout(io.StringIO()), redirect_stderr(io.StringIO()) as errors:
            try:
                return self.examples.main()
            except SystemExit as stop:
                return f"{stop.code}: {errors.getvalue()}"

    def test_local_projects_have_their_own_folder(self):
        folders = []
        self.examples.check_language = lambda name, workdir: folders.append(workdir) or 0
        (self.workdir / "examples").mkdir()
        self.assertEqual(self.main("--language", "python", "--workdir", self.workdir), 0)
        self.assertEqual(self.main("--language", "python", "--workdir", self.workdir, "--local"), 0)
        root = self.workdir.resolve()
        self.assertEqual(folders, [root, root / "local"])
        self.assertEqual(list((self.workdir / "examples").iterdir()), [])

    def test_workdir_in_the_repository_is_refused(self):
        for folder in (self.examples.ROOT, self.examples.ROOT / "docs/assets"):
            for local in ((), ("--local",)):
                with self.subTest(folder=folder, local=local):
                    self.assertIn("outside this repository", self.main("--workdir", folder, *local))
        self.assertTrue(self.examples.EXAMPLES.is_dir())

    def test_every_language_replaces_the_published_package(self):
        original = self.examples.EXAMPLES
        self.examples.use_checkout(self.workdir)
        # The packages themselves are not built here.
        self.examples.build = lambda *command: None
        self.examples.execute = lambda *arguments: ""
        self.examples.native_library = lambda: SCRIPT
        repository = self.workdir / "repository"
        (repository / "com").mkdir(parents=True)
        self.examples.maven_repository = lambda: repository
        self.examples.VERSION = "99.0.0"
        environment = dict(self.examples.os.environ)
        self.addCleanup(lambda: (self.examples.os.environ.clear(), self.examples.os.environ.update(environment)))
        manifests = {"javascript": "package.json", "csharp": "*.csproj", "rust": "Cargo.toml",
                     "kotlin": "build.gradle.kts", "java": "pom.xml", "dart": "pubspec.yaml"}
        for name, language in self.examples.LANGUAGES.items():
            with self.subTest(language=name):
                folder = self.workdir / f"{name}-package"
                folder.mkdir()
                language().local(folder)
                for path in self.examples.EXAMPLES.rglob(manifests.get(name, "no manifest")):
                    published = original / path.relative_to(self.examples.EXAMPLES)
                    self.assertIn(self.examples.PUBLISHED, published.read_text())
                    self.assertNotIn(self.examples.PUBLISHED, path.read_text())


if __name__ == "__main__":
    unittest.main()
