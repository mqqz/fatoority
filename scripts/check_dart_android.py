#!/usr/bin/env python3
"""Check the native libraries inside Flutter release APKs and app bundles."""
import argparse
from pathlib import Path
import struct
from zipfile import ZIP_STORED, ZipFile

LIBRARY = "libfatoora_ffi.so"
PAGE = 16384
# ABI: (ELF machine, is 64-bit)
ABIS = {"armeabi-v7a": (40, False), "arm64-v8a": (183, True), "x86_64": (62, True)}


def elf_info(data):
    """Return (machine, is 64-bit, smallest LOAD segment alignment) of a little-endian ELF."""
    if data[:4] != b"\x7fELF" or data[5] != 1:
        raise ValueError("not a little-endian ELF file")
    wide = data[4] == 2
    machine = struct.unpack_from("<H", data, 18)[0]
    offset = struct.unpack_from("<Q" if wide else "<I", data, 32 if wide else 28)[0]
    size, count = struct.unpack_from("<HH", data, 54 if wide else 42)
    alignments = []
    for index in range(count):
        header = offset + index * size
        if struct.unpack_from("<I", data, header)[0] == 1:
            alignments.append(struct.unpack_from("<Q" if wide else "<I", data, header + (48 if wide else 28))[0])
    if not alignments:
        raise ValueError("no LOAD segments")
    return machine, wide, min(alignments)


def check(package, expected):
    """Check one APK or AAB holds exactly the expected ABIs, each with an aligned library."""
    prefix = "base/lib/" if package.suffix == ".aab" else "lib/"
    with ZipFile(package) as archive:
        libraries = [i for i in archive.infolist() if i.filename.startswith(prefix) and i.filename.endswith(".so")]
        abis = {i.filename[len(prefix):].split("/")[0] for i in libraries}
        if abis != set(expected):
            raise ValueError(f"{package.name}: ABIs {sorted(abis)}, expected {sorted(expected)}")
        for abi in expected:
            if f"{prefix}{abi}/{LIBRARY}" not in {i.filename for i in libraries}:
                raise ValueError(f"{package.name}: {abi} lacks {LIBRARY}")
        for info in libraries:
            machine, wide, alignment = elf_info(archive.read(info))
            abi = info.filename[len(prefix):].split("/")[0]
            if (machine, wide) != ABIS[abi]:
                raise ValueError(f"{package.name}: {info.filename} is built for another architecture")
            if wide and alignment < PAGE:
                raise ValueError(f"{package.name}: {info.filename} has {alignment}-byte ELF alignment")
            if package.suffix == ".apk" and info.compress_type != ZIP_STORED:
                raise ValueError(f"{package.name}: {info.filename} is compressed")
    print(f"{package.name}: {', '.join(sorted(abis))} OK ({package.stat().st_size:,} bytes)")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("outputs", type=Path, help="Directory with app-<abi>-release.apk and app-release.aab")
    args = parser.parse_args()
    try:
        for abi in ABIS:
            check(args.outputs / f"app-{abi}-release.apk", [abi])
        check(args.outputs / "app-release.aab", list(ABIS))
    except (ValueError, OSError) as error:
        raise SystemExit(f"Android package check failed: {error}") from error


if __name__ == "__main__":
    main()
