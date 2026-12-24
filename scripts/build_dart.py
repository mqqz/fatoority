#!/usr/bin/env python3
"""Stage native libraries for bindings/dart and prepare the Android proof app."""
import argparse
import os
from pathlib import Path
import platform
import shutil
import subprocess

ROOT = Path(__file__).resolve().parents[1]
PROJECT = ROOT / "bindings/dart"
FIXTURES = ROOT / "fatoora-core/tests/fixtures"
# Flutter's minimum supported Android version.
ANDROID_API = 24
# Dart architecture: (Rust target, NDK clang prefix)
ANDROID = {
    "arm": ("armv7-linux-androideabi", "armv7a-linux-androideabi"),
    "arm64": ("aarch64-linux-android", "aarch64-linux-android"),
    "x64": ("x86_64-linux-android", "x86_64-linux-android"),
}


def build(target=None, env=None):
    command = ["cargo", "build", "--locked", "-p", "fatoora-ffi", "--profile", "jvm-release"]
    if target:
        command += ["--target", target]
    subprocess.run(command, cwd=ROOT, env=env, check=True)
    output = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")).resolve()
    return (output / target if target else output) / "jvm-release"


def stage(library, name):
    destination = PROJECT / "native" / name / library.name
    destination.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(library, destination)
    print(f"Staged {destination.relative_to(ROOT)} ({destination.stat().st_size:,} bytes)")


def build_android(arch, ndk):
    rust, clang = ANDROID[arch]
    toolchain = ndk.resolve() / "toolchains/llvm/prebuilt/linux-x86_64/bin"
    variable = rust.replace("-", "_")
    compiler = str(toolchain / f"{clang}{ANDROID_API}-clang")
    env = dict(os.environ) | {
        f"CARGO_TARGET_{variable.upper()}_LINKER": compiler,
        # 16 KiB pages are required on 64-bit Android 15+ devices.
        f"CARGO_TARGET_{variable.upper()}_RUSTFLAGS": "-C link-arg=-Wl,-z,max-page-size=16384",
        f"CC_{variable}": compiler,
        f"CXX_{variable}": f"{compiler}++",
        f"AR_{variable}": str(toolchain / "llvm-ar"),
        "ANDROID_NDK_ROOT": str(ndk.resolve()),
    }
    stage(build(rust, env) / "libfatoora_ffi.so", f"android_{arch}")


def build_host():
    system, filename = {
        "Linux": ("linux", "libfatoora_ffi.so"),
        "Darwin": ("macos", "libfatoora_ffi.dylib"),
        "Windows": ("windows", "fatoora_ffi.dll"),
    }[platform.system()]
    arch = {"x86_64": "x64", "AMD64": "x64", "aarch64": "arm64", "arm64": "arm64"}[platform.machine()]
    stage(build() / filename, f"{system}_{arch}")


def prepare_proof_app():
    assets = PROJECT / "android_proof/assets"
    assets.mkdir(exist_ok=True)
    for name, source in {
        "invoice.xml": "sdk-parity/cases/simplified-invoice/input.xml",
        "certificate.der": "sdk-parity/credentials/certificate.der",
        "private-key.der": "sdk-parity/credentials/private-key.der",
        "csr.properties": "csr-configs/csr-config-example-EN.properties",
    }.items():
        shutil.copyfile(FIXTURES / source, assets / name)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--android", choices=ANDROID, action="append", default=[],
                        help="Android architecture to build instead of the host; repeatable")
    parser.add_argument("--ndk", type=Path, help="Android NDK r28+; required with --android")
    parser.add_argument("--proof-app", action="store_true", help="Only copy fixtures into the proof app")
    args = parser.parse_args()
    if args.android and not args.ndk:
        parser.error("--android requires --ndk")
    if args.proof_app:
        prepare_proof_app()
    elif args.android:
        for arch in args.android:
            build_android(arch, args.ndk)
    else:
        build_host()


if __name__ == "__main__":
    main()
