"""SDK replacement must never inherit files from a previous Java benchmark setup."""

import base64
import hashlib
import json
import importlib.util
from pathlib import Path
import tempfile
import unittest
from unittest import mock
from zipfile import ZipFile

SPEC = importlib.util.spec_from_file_location(
    "java_benchmark_setup",
    Path(__file__).resolve().parents[2] / "bench/java/setup.py",
)
setup = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(setup)

JAR = b"official jar"


class JavaBenchmarkSetupTests(unittest.TestCase):
    def setUp(self):
        patcher = mock.patch.object(setup, "JAR_SHA256", hashlib.sha256(JAR).hexdigest())
        patcher.start()
        self.addCleanup(patcher.stop)

    def files(self, extra=False, omit=None, jar=JAR):
        files = {f"sdk/Apps/{setup.JAR}": jar, "sdk/Apps/fatoora": b"launcher"}
        for relative in setup.REQUIRED[1:]:
            files["sdk/" + relative] = b"rules"
        files["sdk/Data/Certificates/cert.pem"] = b"not copied"
        if extra:
            files["sdk/Data/Rules/obsolete.xsl"] = b"old"
        return {name: data for name, data in files.items() if omit is None or not name.endswith(omit)}

    def make_archive(self, path, **options):
        with ZipFile(path, "w") as archive:
            for name, data in self.files(**options).items():
                archive.writestr(name, data)

    def make_directory(self, path, **options):
        for name, data in self.files(**options).items():
            target = path / name
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(data)
        return path / "sdk"

    def test_zip_and_directory_copy_only_the_jar_schemas_and_rules(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            archive = root / "sdk.zip"
            self.make_archive(archive)
            for source in (archive, self.make_directory(root / "extracted")):
                with self.subTest(source=source.name):
                    work = root / f"work-{source.name}"
                    work.mkdir()
                    official = setup.prepare_sdk(source, work)
                    copied = sorted(str(path.relative_to(official)) for path in official.rglob("*") if path.is_file())
                    self.assertEqual(copied, sorted(setup.REQUIRED))

    def test_replacement_removes_old_sdk_config_native_and_build_outputs(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            work = root / "work"
            work.mkdir()
            archive = root / "sdk.zip"
            self.make_archive(archive, extra=True)
            setup.prepare_sdk(archive, work)
            for relative in ("build/install/stale.jar", "config/config.json", "native/old.so", "results/keep.json"):
                path = work / relative
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text("old")
            self.make_archive(archive)
            official = setup.prepare_sdk(archive, work)
            self.assertEqual((official / setup.JAR).read_bytes(), JAR)
            self.assertFalse(list(official.rglob("obsolete*")))
            for name in ("build", "config", "native"):
                self.assertFalse((work / name).exists(), name)
            self.assertEqual((work / "results/keep.json").read_text(), "old")

    def test_incomplete_or_unpinned_sdk_cannot_borrow_the_previous_one(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            work = root / "work"
            work.mkdir()
            archive = root / "sdk.zip"
            self.make_archive(archive, extra=True)
            setup.prepare_sdk(archive, work)
            cases = [
                ({"omit": setup.JAR}, "Incomplete official SDK"),
                ({"omit": "CEN-EN16931-UBL.xsl"}, "Incomplete official SDK"),
                ({"jar": b"another release"}, "Unexpected .* checksum"),
            ]
            for options, message in cases:
                with self.subTest(options=options):
                    self.make_archive(archive, **options)
                    with self.assertRaisesRegex(ValueError, message):
                        setup.prepare_sdk(archive, work)
                    self.assertTrue((work / "official/Data/Rules/obsolete.xsl").is_file())
                    self.assertFalse(list(work.glob("sdk-*")))

    def test_config_points_the_validator_at_fixture_credentials(self):
        with tempfile.TemporaryDirectory() as temporary:
            work = Path(temporary)
            official = work / "official"
            setup.write_config(work, official)
            config = json.loads((work / "config/config.json").read_text())
            self.assertEqual(config["xsdPath"], str(official / setup.REQUIRED[1]))
            self.assertEqual(Path(config["pihPath"]).read_text(),
                             "NWZlY2ViNjZmZmM4NmYzOGQ5NTI3ODZjNmQ2OTZjNzljMmRiYzIzOWRkNGU5MWI0NjcyOWQ3M2EyN2ZiNTdlOQ==")
            certificate = (setup.FIXTURES / "credentials/certificate.der").read_bytes()
            self.assertEqual(base64.b64decode(Path(config["certPath"]).read_text()), certificate)


if __name__ == "__main__":
    unittest.main()
