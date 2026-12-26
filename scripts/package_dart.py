#!/usr/bin/env python3
"""Assemble the pub.dev package from bindings/dart and staged native libraries.

Pub applies the .gitignore files above a package, so the output must be outside
the repository. Publish it with `dart pub publish` from the output directory.

bindings/dart itself lacks the native libraries and must not be published. Its
pubspec.yaml cannot say `publish_to: none`, because pub.dev then fails to verify
the repository. It has no LICENSE instead, which pub refuses to publish.
"""
import argparse
from pathlib import Path
import re
import shutil
import struct

from check_dart_android import PAGE, elf_info
from check_native_packages import RULE_NOTICES

ROOT = Path(__file__).resolve().parents[1]
PROJECT = ROOT / "bindings/dart"
NOTICES = ROOT / "fatoora-core/tests/fixtures/business-rules"
FILES = ("lib", "hook", "example", "README.md", "CHANGELOG.md", "pubspec.yaml")
# Target directory: (library, format, CPU type in that format)
ELF, PE, MACHO = "ELF", "PE", "Mach-O"
TARGETS = {
    "android_arm": ("libfatoora_ffi.so", ELF, 40),
    "android_arm64": ("libfatoora_ffi.so", ELF, 183),
    "android_x64": ("libfatoora_ffi.so", ELF, 62),
    "ios_arm64": ("libfatoora_ffi.dylib", MACHO, 0x100000C),
    "ios_simulator_arm64": ("libfatoora_ffi.dylib", MACHO, 0x100000C),
    "ios_simulator_x64": ("libfatoora_ffi.dylib", MACHO, 0x1000007),
    "linux_x64": ("libfatoora_ffi.so", ELF, 62),
    "macos_arm64": ("libfatoora_ffi.dylib", MACHO, 0x100000C),
    "macos_x64": ("libfatoora_ffi.dylib", MACHO, 0x1000007),
    "windows_x64": ("fatoora_ffi.dll", PE, 0x8664),
}
# Mach-O platform numbers; a device and a simulator library differ only in this.
PLATFORMS = {"macos": 1, "ios": 2, "ios_simulator": 7}
# pub.dev's limits are 100 MB compressed and 256 MB uncompressed.
MAX_BYTES = 256_000_000


def macho_platform(data):
    """Return the platform in LC_BUILD_VERSION, or macOS for its older command."""
    offset = 32
    for _ in range(struct.unpack_from("<I", data, 16)[0]):
        command, size = struct.unpack_from("<II", data, offset)
        if command == 0x32:
            return struct.unpack_from("<I", data, offset + 8)[0]
        if command == 0x24:
            return PLATFORMS["macos"]
        offset += size
    raise ValueError("no platform load command")


def check_library(target, data, symbols):
    """Check a library is for its target and exports everything the Dart code calls."""
    _, kind, cpu = TARGETS[target]
    if kind == ELF:
        machine, wide, alignment = elf_info(data)
        if machine != cpu:
            raise ValueError(f"{target}: built for ELF machine {machine}")
        if target.startswith("android") and wide and alignment < PAGE:
            raise ValueError(f"{target}: {alignment}-byte page alignment")
    elif kind == PE:
        header = struct.unpack_from("<I", data, 0x3C)[0] if data[:2] == b"MZ" else 0
        if data[header:header + 4] != b"PE\0\0" or struct.unpack_from("<H", data, header + 4)[0] != cpu:
            raise ValueError(f"{target}: not a matching Windows library")
    else:
        if struct.unpack_from("<II", data) != (0xFEEDFACF, cpu):
            raise ValueError(f"{target}: not a matching Mach-O library")
        if macho_platform(data) != PLATFORMS[target.rsplit("_", 1)[0]]:
            raise ValueError(f"{target}: built for another Apple platform")
    names = set(re.findall(rb"\0_?(fatoora_\w+|diplomat_\w+)(?=\0)", data))
    if missing := sorted(symbol for symbol in symbols if symbol.encode() not in names):
        raise ValueError(f"{target}: library does not match the Dart code; it lacks {missing[:5]}")


def join_licenses(entries):
    """Use Flutter's multi-license format, which adds each entry to an app's license page."""
    return f"\n{'-' * 80}\n".join(f"{name}\n\n{text.strip()}" for name, text in entries) + "\n"


def license_texts():
    """Return LICENSE, for pub.dev, and NOTICES, which Flutter reads in its place.

    pub.dev recognizes no license at all if LICENSE also has the third-party notices.
    """
    own = [("fatoority", (ROOT / name).read_text()) for name in ("LICENSE-MIT", "LICENSE-APACHE")]
    third_party = [
        ("fatoority third-party notices", (ROOT / "THIRD_PARTY_NOTICES.md").read_text()),
        *(("ZATCA validation rules", (NOTICES / name).read_text()) for name in RULE_NOTICES),
    ]
    return join_licenses(own), join_licenses(own + third_party)


def assemble(output, targets):
    if output.exists() and any(output.iterdir()):
        raise ValueError(f"{output} is not empty")
    if ROOT in output.resolve().parents:
        raise ValueError("the output must be outside the repository")
    output.mkdir(parents=True, exist_ok=True)
    for name in FILES:
        source = PROJECT / name
        (shutil.copytree if source.is_dir() else shutil.copyfile)(source, output / name)
    for name, text in zip(("LICENSE", "NOTICES"), license_texts()):
        (output / name).write_text(text)
    (output / "THIRD_PARTY_NOTICES.md").write_bytes((ROOT / "THIRD_PARTY_NOTICES.md").read_bytes())
    (output / "licenses/zatca").mkdir(parents=True)
    for name in RULE_NOTICES:
        (output / "licenses/zatca" / name).write_bytes((NOTICES / name).read_bytes())

    raw = "".join(path.read_text() for path in (PROJECT / "lib/src/raw").glob("*.dart"))
    symbols = set(re.findall(r"symbol: '(\w+)'", raw))
    if len(symbols) < 100:
        raise ValueError("could not read the symbols the Dart code uses")
    for target in targets:
        library = PROJECT / "native" / target / TARGETS[target][0]
        if not library.is_file():
            raise ValueError(f"missing {library.relative_to(ROOT)}; see scripts/build_dart.py")
        data = library.read_bytes()
        check_library(target, data, symbols)
        destination = output / "native" / target / library.name
        destination.parent.mkdir(parents=True)
        destination.write_bytes(data)
        print(f"{target}: {len(data):,} bytes, {len(symbols)} symbols")
    total = sum(path.stat().st_size for path in output.rglob("*") if path.is_file())
    if total > MAX_BYTES:
        raise ValueError(f"package is {total:,} bytes; pub.dev allows {MAX_BYTES:,}")
    print(f"Assembled {output} ({total:,} bytes)")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path, help="New directory outside the repository")
    parser.add_argument("--target", choices=TARGETS, action="append",
                        help="Only include this target, for local checks; repeatable")
    args = parser.parse_args()
    try:
        assemble(args.output, args.target or list(TARGETS))
    except (ValueError, OSError) as error:
        raise SystemExit(f"Dart packaging failed: {error}") from error


if __name__ == "__main__":
    main()
