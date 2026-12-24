#!/usr/bin/env python3
"""Generate the Dart bindings with the pinned generator (install_dart_generator.py)."""
import argparse
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

import dart_facade

ROOT = Path(__file__).resolve().parents[1]
OUTPUT = ROOT / "bindings/dart/lib/src/raw"
FACADE = ROOT / "bindings/dart/lib/src/facade.g.dart"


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
        facade = dart_facade.build({p.name: p.read_text() for p in generated.iterdir()}).encode()
        if args.check:
            files = {p.name: p.read_bytes() for p in generated.iterdir()}
            if files != {p.name: p.read_bytes() for p in OUTPUT.glob("*")} or (
                    facade != FACADE.read_bytes()):
                raise SystemExit("Stale Dart bindings; run scripts/generate_dart.py")
        else:
            shutil.rmtree(OUTPUT, ignore_errors=True)
            shutil.copytree(generated, OUTPUT)
            FACADE.write_bytes(facade)


if __name__ == "__main__":
    main()
