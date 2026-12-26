import importlib.util
from pathlib import Path
import struct
import sys
import tempfile
import unittest

SCRIPTS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(SCRIPTS))
SPEC = importlib.util.spec_from_file_location("package_dart", SCRIPTS / "package_dart.py")
package = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(package)

NAMES = b"\0fatoora_Xml_hash\0diplomat_alloc\0"
SYMBOLS = {"fatoora_Xml_hash", "diplomat_alloc"}


def elf(machine, alignment=16384):
    header = bytearray(120)
    header[:6] = b"\x7fELF\x02\x01"
    struct.pack_into("<H", header, 18, machine)
    struct.pack_into("<Q", header, 32, 64)
    struct.pack_into("<HH", header, 54, 56, 1)
    struct.pack_into("<I", header, 64, 1)
    struct.pack_into("<Q", header, 64 + 48, alignment)
    return bytes(header) + NAMES


def pe(machine):
    data = bytearray(80)
    data[:2] = b"MZ"
    struct.pack_into("<I", data, 0x3C, 64)
    data[64:68] = b"PE\0\0"
    struct.pack_into("<H", data, 68, machine)
    return bytes(data) + NAMES


def macho(cpu, platform):
    data = struct.pack("<8I", 0xFEEDFACF, cpu, 0, 6, 2, 48, 0, 0)
    data += struct.pack("<6I", 0x1B, 24, 0, 0, 0, 0)  # LC_UUID
    data += struct.pack("<6I", 0x32, 24, platform, 0, 0, 0)
    return data + NAMES.replace(b"\0f", b"\0_f").replace(b"\0d", b"\0_d")


class DartPackage(unittest.TestCase):
    def test_accepts_matching_libraries(self):
        for target, data in {
            "linux_x64": elf(62, 4096), "android_arm64": elf(183), "windows_x64": pe(0x8664),
            "macos_arm64": macho(0x100000C, 1), "ios_arm64": macho(0x100000C, 2),
            "ios_simulator_x64": macho(0x1000007, 7),
        }.items():
            with self.subTest(target=target):
                package.check_library(target, data, SYMBOLS)

    def test_rejects_wrong_platforms(self):
        for target, data in {
            "linux_x64": elf(183), "android_x64": elf(62, 4096), "windows_x64": pe(0x14C),
            "macos_x64": macho(0x100000C, 1), "ios_arm64": macho(0x100000C, 7),
            "ios_simulator_arm64": macho(0x100000C, 2),
        }.items():
            with self.subTest(target=target), self.assertRaises(ValueError):
                package.check_library(target, data, SYMBOLS)

    def test_rejects_a_library_from_another_version(self):
        with self.assertRaisesRegex(ValueError, "lacks.*fatoora_New_call"):
            package.check_library("linux_x64", elf(62), SYMBOLS | {"fatoora_New_call"})

    def test_rejects_output_inside_the_repository(self):
        with self.assertRaisesRegex(ValueError, "outside"):
            package.assemble(package.ROOT / "dist/dart-package", [])
        with tempfile.TemporaryDirectory() as directory:
            (Path(directory) / "file").touch()
            with self.assertRaisesRegex(ValueError, "not empty"):
                package.assemble(Path(directory), [])

    def test_notices_list_every_license(self):
        license_, notices = package.license_texts()
        self.assertEqual(license_.count("-" * 80 + "\n"), 1)
        self.assertEqual(notices.count("-" * 80 + "\n"), 5)
        self.assertTrue(notices.startswith(license_.rstrip()))
        for needed in ("MIT License", "Apache License"):
            self.assertIn(needed, license_)
        for needed in ("GNU LESSER", "OASIS"):
            self.assertNotIn(needed, license_)
            self.assertIn(needed, notices)

    def test_source_directory_is_verifiable_but_not_publishable(self):
        # pub.dev rejects any publish_to key; pub refuses a package with no LICENSE.
        self.assertNotIn("publish_to", (package.PROJECT / "pubspec.yaml").read_text())
        self.assertFalse((package.PROJECT / "LICENSE").exists())


if __name__ == "__main__":
    unittest.main()
