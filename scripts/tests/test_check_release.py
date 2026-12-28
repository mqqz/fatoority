import importlib.util
import json
from pathlib import Path
import subprocess
import tempfile
import unittest


SCRIPT = Path(__file__).resolve().parents[1] / "check_release.py"
SPEC = importlib.util.spec_from_file_location("check_release", SCRIPT)
release = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(release)


class ReleaseChecks(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        subprocess.run(["git", "init", "-q"], cwd=self.root, check=True)
        self.write("Cargo.toml", '[workspace]\nmembers = ["core", "derive"]\n')
        self.write("core/Cargo.toml", '''[package]
name = "fatoora-core"
version = "0.2.0"
[dependencies]
fatoora-derive = { path = "../derive", version = "0.2.0" }
''')
        self.write("derive/Cargo.toml", '[package]\nname = "fatoora-derive"\nversion = "0.2.0"\n')
        self.write("Cargo.lock", '''[[package]]
name = "fatoora-core"
version = "0.2.0"
[[package]]
name = "fatoora-derive"
version = "0.2.0"
''')
        self.write("bindings/python/pyproject.toml", '[project]\nname = "fatoority"\nversion = "0.2.0"\n')
        self.write("bindings/python/uv.lock", '[[package]]\nname = "fatoority"\nversion = "0.2.0"\n')

    def write(self, name, value):
        path = self.root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(value)

    def replace(self, name, before, after):
        path = self.root / name
        path.write_text(path.read_text().replace(before, after))

    def test_consistent_candidate_and_tag(self):
        self.assertEqual(release.check_release(self.root), "0.2.0")
        self.assertEqual(release.check_release(self.root, "v0.2.0"), "0.2.0")

    def test_marked_compatibility_code_is_refused_from_1_0(self):
        marker = "COMPAT" + "(1.0)"
        self.write("core/src/lib.rs", f"// {marker}: callers of 0.8 use this; remove it.\n")
        self.write("docs/contributing.md", f"Write `{marker}: ...`.\n")
        subprocess.run(["git", "add", "."], cwd=self.root, check=True)
        self.assertEqual(release.check_release(self.root), "0.2.0")
        for version in ("1.0.0", "1.2.0", "10.0.0"):
            with self.subTest(version=version), self.assertRaisesRegex(ValueError, "core/src/lib.rs:1:"):
                release.check_compat(self.root, version)
        for path in (*self.root.rglob("*.toml"), *self.root.rglob("*.lock")):
            path.write_text(path.read_text().replace("0.2.0", "1.0.0"))
        with self.assertRaisesRegex(ValueError, "core/src/lib.rs:1:"):
            release.check_release(self.root)
        self.write("core/src/lib.rs", "")
        self.assertEqual(release.check_release(self.root), "1.0.0")

    def test_markers_that_cannot_be_searched_are_an_error(self):
        (self.root / ".git/HEAD").unlink()
        for version in ("0.9.0", "1.0.0"):
            with self.subTest(version=version), self.assertRaisesRegex(ValueError, "Cannot search"):
                release.check_compat(self.root, version)

    def test_javascript_package_and_lock_versions(self):
        self.write("bindings/js/package.json", json.dumps({"version": "0.2.0"}))
        lock = {"version": "0.2.0", "packages": {"": {"version": "0.2.0"}}}
        self.write("bindings/js/package-lock.json", json.dumps(lock))
        self.assertEqual(release.check_release(self.root), "0.2.0")
        lock["packages"][""]["version"] = "0.1.0"
        self.write("bindings/js/package-lock.json", json.dumps(lock))
        with self.assertRaisesRegex(ValueError, "JavaScript"):
            release.check_release(self.root)

    def test_dotnet_package_version(self):
        self.write("bindings/dotnet/Fatoora.csproj", '<Project><PropertyGroup><Version>0.2.0</Version></PropertyGroup></Project>')
        self.assertEqual(release.check_release(self.root), "0.2.0")
        self.replace("bindings/dotnet/Fatoora.csproj", "0.2.0", "0.1.3")
        with self.assertRaisesRegex(ValueError, "C# package"):
            release.check_release(self.root)

    def test_tool_workspaces_reject_stale_transitive_sdk_versions(self):
        for directory, core_path in (("fuzz", "../core"), ("scripts/xsd-compat", "../../core"),
                                     ("interop/pkcs11", "../../core")):
            with self.subTest(directory=directory):
                self.write(f"{directory}/Cargo.toml", f'''[package]
name = "tool"
version = "0.0.0"
[workspace]
[dependencies]
fatoora-core = {{ path = "{core_path}" }}
''')
                self.write(f"{directory}/Cargo.lock", self.root.joinpath("Cargo.lock").read_text())
                self.assertEqual(release.check_release(self.root), "0.2.0")
                self.replace(f"{directory}/Cargo.lock", 'name = "fatoora-derive"\nversion = "0.2.0"', 'name = "fatoora-derive"\nversion = "0.1.3"')
                with self.assertRaisesRegex(ValueError, "must be locked"):
                    release.check_release(self.root)
                self.replace(f"{directory}/Cargo.lock", 'version = "0.1.3"', 'version = "0.2.0"')

    def test_consumer_without_a_tracked_lockfile_is_not_checked(self):
        self.write("interop/consumer/Cargo.toml", '[workspace]\n[dependencies]\nfatoora-core = { path = "../../core" }\n')
        self.assertEqual(release.check_release(self.root), "0.2.0")

    def test_changelogs_have_the_version(self):
        for name, heading in (("bindings/dart/CHANGELOG.md", "## {}\n"), ("CHANGELOG.md", "## [{}] - 2026-01-01\n")):
            with self.subTest(name=name):
                # A version in the text, or one that only starts the same, is no heading.
                for stale in (heading.format("0.1.3") + "Before 0.2.0\n", heading.format("0.2.01")):
                    self.write(name, stale)
                    with self.assertRaisesRegex(ValueError, f"{name} needs the heading"):
                        release.check_release(self.root)
                self.write(name, "## Unreleased\n\n" + heading.format("0.2.0") + heading.format("0.1.3"))
                self.assertEqual(release.check_release(self.root), "0.2.0")

    def test_install_guides_name_the_version(self):
        for name, text in (
            ("README.md", 'implementation("com.fatoority:fatoority:{}")\nUse `com.fatoority:fatoority-android:0.2.0`.\n'),
            ("bindings/kotlin/README.md", "<artifactId>fatoority</artifactId>\n  <version>{}</version>\n"),
            ("bindings/kotlin/DEVELOPMENT.md", "Use `com.fatoority:fatoority-android:{}`.\n"),
            ("bindings/dotnet/DEVELOPMENT.md", "dotnet add package Fatoority --version {}\n"),
        ):
            with self.subTest(name=name):
                self.write(name, text.format("0.2.0"))
                self.assertEqual(release.check_release(self.root), "0.2.0")
                self.write(name, text.format("0.1.3"))
                with self.assertRaisesRegex(ValueError, f"{name} must install 0.2.0"):
                    release.check_release(self.root)
                self.write(name, "")

    def test_documentation_projects_use_the_published_version(self):
        manifests = {
            "java/pom.xml": "<artifactId>fatoority-guide</artifactId><version>1.0</version>"
                            "<artifactId>fatoority</artifactId><version>0.1.3</version>",
            "journey/csharp/Journey.csproj": '<PackageReference Include="Fatoority" Version="0.1.3" />',
            "journey/dart/pubspec.yaml": "name: fatoority_sandbox_journey\ndependencies:\n  fatoority: 0.1.3\n",
            "journey/python/requirements.txt": "fatoority==0.1.3\n",
            "journey/rust/Cargo.toml": '[package]\nname = "fatoority-sandbox-journey"\nversion = "0.1.0"\n'
                                       '[dependencies]\nfatoora-core = { version = "0.1.3" }\n',
            "journey/typescript/package.json": '{"name": "fatoority-sandbox-journey", "dependencies": {"fatoority": "0.1.3"}}',
            "kotlin/build.gradle.kts": 'implementation("com.fatoority:fatoority:0.1.3")\n',
        }
        # The packages are ahead of the documentation until they are published.
        self.write("docs/languages.yml", "# Comment\nversion: 0.1.3\n")
        for name, text in manifests.items():
            self.write(f"docs/assets/examples/{name}", text)
        self.assertEqual(release.check_release(self.root), "0.2.0")
        for name in manifests:
            with self.subTest(name=name):
                path = f"docs/assets/examples/{name}"
                self.replace(path, "0.1.3", "0.1.2")
                with self.assertRaisesRegex(ValueError, f"{name} must use 0.1.3"):
                    release.check_release(self.root)
                self.replace(path, "0.1.2", "0.1.3")
        for languages, message in (("version: 0.10.0\n", "later than 0.2.0"), ("version: next\n", "no version")):
            self.write("docs/languages.yml", languages)
            with self.assertRaisesRegex(ValueError, message):
                release.check_release(self.root)

    def test_tool_workspace_rejects_missing_direct_sdk_entry(self):
        self.write("fuzz/Cargo.toml", '[workspace]\n[dependencies]\nfatoora-core = { path = "../core" }\n')
        self.write("fuzz/Cargo.lock", '[[package]]\nname = "tool"\nversion = "0.0.0"\n')
        with self.assertRaisesRegex(ValueError, "fatoora-core must be locked"):
            release.check_release(self.root)

    def test_rejects_wrong_tag_or_manual_branch(self):
        for tag in ("v0.1.3", "0.2.0", "main", "v0.2.0-rc.1", ""):
            with self.subTest(tag=tag), self.assertRaises(ValueError):
                release.check_release(self.root, tag)

    def test_rejects_stale_versions(self):
        for name in ("derive/Cargo.toml", "Cargo.lock", "bindings/python/pyproject.toml", "bindings/python/uv.lock"):
            with self.subTest(name=name):
                self.replace(name, 'version = "0.2.0"', 'version = "0.1.3"')
                with self.assertRaises(ValueError):
                    release.check_release(self.root)
                self.replace(name, 'version = "0.1.3"', 'version = "0.2.0"')

    def test_kotlin_version_matches_workspace(self):
        self.write("bindings/kotlin/build.gradle.kts", 'version = "0.2.0"\n')
        self.assertEqual(release.check_release(self.root), "0.2.0")
        self.write("bindings/kotlin/build.gradle.kts", 'version = "0.1.3"\n')
        with self.assertRaisesRegex(ValueError, "Kotlin package version"):
            release.check_release(self.root)

    def test_dart_version_matches_workspace(self):
        self.write("bindings/dart/pubspec.yaml", "name: fatoority\nversion: 0.2.0\n")
        self.assertEqual(release.check_release(self.root), "0.2.0")
        self.write("bindings/dart/pubspec.yaml", "name: fatoority\nversion: 0.1.3\n")
        with self.assertRaisesRegex(ValueError, "Dart package version"):
            release.check_release(self.root)

    def test_rejects_stale_internal_dependency(self):
        self.replace("core/Cargo.toml", 'path = "../derive", version = "0.2.0"', 'path = "../derive", version = "0.1.3"')
        with self.assertRaises(ValueError):
            release.check_release(self.root)

    def test_rejects_unversioned_path_dependency(self):
        self.replace("core/Cargo.toml", ', version = "0.2.0"', '')
        with self.assertRaises(ValueError):
            release.check_release(self.root)

    def test_rejects_missing_lock_entry(self):
        self.write("Cargo.lock", '[[package]]\nname = "fatoora-derive"\nversion = "0.2.0"\n')
        with self.assertRaises(ValueError):
            release.check_release(self.root)


if __name__ == "__main__":
    unittest.main()
