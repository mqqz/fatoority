from pathlib import Path
import struct
import sys
import tempfile
import unittest
from zipfile import ZIP_DEFLATED, ZIP_STORED, ZipFile

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import check_dart_android as checker


def elf(machine, wide, alignment):
    """A minimal ELF with one LOAD segment."""
    data = bytearray(128)
    data[:6] = b"\x7fELF" + bytes([2 if wide else 1, 1])
    struct.pack_into("<H", data, 18, machine)
    struct.pack_into("<Q" if wide else "<I", data, 32 if wide else 28, 64)
    struct.pack_into("<HH", data, 54 if wide else 42, 56 if wide else 32, 1)
    struct.pack_into("<I", data, 64, 1)
    struct.pack_into("<Q" if wide else "<I", data, 64 + (48 if wide else 28), alignment)
    return bytes(data)


class DartAndroidPackages(unittest.TestCase):
    def check(self, files, expected=("arm64-v8a",), name="app.apk", compression=ZIP_STORED):
        with tempfile.TemporaryDirectory() as directory:
            package = Path(directory) / name
            with ZipFile(package, "w", compression) as archive:
                for path, data in files.items():
                    archive.writestr(path, data)
            checker.check(package, list(expected))

    def test_accepts_aligned_libraries(self):
        library = elf(183, True, 16384)
        self.check({"lib/arm64-v8a/libfatoora_ffi.so": library})
        self.check({"base/lib/arm64-v8a/libfatoora_ffi.so": library}, name="app.aab", compression=ZIP_DEFLATED)
        self.check({"lib/armeabi-v7a/libfatoora_ffi.so": elf(40, False, 4096)}, ["armeabi-v7a"])

    def test_rejects_bad_packages(self):
        path = "lib/arm64-v8a/libfatoora_ffi.so"
        good = elf(183, True, 16384)
        cases = {
            "ELF alignment": ({path: elf(183, True, 4096)}, ZIP_STORED),
            "another architecture": ({path: elf(62, True, 16384)}, ZIP_STORED),
            "lacks": ({"lib/arm64-v8a/libflutter.so": good}, ZIP_STORED),
            "expected": ({path: good, "lib/x86_64/libfatoora_ffi.so": elf(62, True, 16384)}, ZIP_STORED),
            "compressed": ({path: good}, ZIP_DEFLATED),
            "not a little-endian ELF": ({path: b"nope" * 8}, ZIP_STORED),
        }
        for message, (files, compression) in cases.items():
            with self.subTest(message), self.assertRaisesRegex(ValueError, message):
                self.check(files, compression=compression)


if __name__ == "__main__":
    unittest.main()
