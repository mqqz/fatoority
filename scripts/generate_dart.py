#!/usr/bin/env python3
"""Generate the raw Dart bindings with the pinned generator (install_dart_generator.py)."""
import argparse
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
OUTPUT = ROOT / "bindings/dart/lib/src/raw"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="Fail if checked-in bindings differ")
    args = parser.parse_args()
    tool = os.environ.get("DIPLOMAT_TOOL_DART", str(ROOT / ".tools/diplomat-dart/bin" /
        ("diplomat-tool.exe" if os.name == "nt" else "diplomat-tool")))
    with tempfile.TemporaryDirectory() as directory:
        generated = Path(directory)
        subprocess.run([tool, "--silent", "--entry", "fatoora-ffi/src/lib.rs", "dart", directory],
                       cwd=ROOT, check=True)
        if args.check:
            files = {p.name: p.read_bytes() for p in generated.iterdir()}
            if files != {p.name: p.read_bytes() for p in OUTPUT.glob("*")}:
                raise SystemExit("Stale Dart bindings; run scripts/generate_dart.py")
        else:
            shutil.rmtree(OUTPUT, ignore_errors=True)
            shutil.copytree(generated, OUTPUT)


if __name__ == "__main__":
    main()
