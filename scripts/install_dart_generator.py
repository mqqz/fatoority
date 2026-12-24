#!/usr/bin/env python3
"""Install the pinned Dart generator from the reviewed fork revision."""
import argparse
from pathlib import Path
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
REVISION = "eefa0e26cbfe268ae8ee05b1b4b49965a226b6ef"
SOURCE = "https://github.com/mqqz/diplomat.git"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=ROOT / ".tools/diplomat-dart")
    parser.add_argument("--source", default=SOURCE,
                        help="git repository to fetch REVISION from (e.g. a local fork clone)")
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as directory:
        source = Path(directory)
        def run(*command):
            subprocess.run(command, cwd=source, check=True)
        run("git", "init", "--quiet")
        run("git", "fetch", "--depth=1", args.source, REVISION)
        run("git", "checkout", "--detach", "FETCH_HEAD")
        run("cargo", "test", "-p", "diplomat-tool", "--locked")
        run("cargo", "install", "--path", str(source / "tool"), "--locked",
            "--root", str(args.root.resolve()), "--force")


if __name__ == "__main__":
    main()
