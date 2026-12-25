#!/usr/bin/env python3
"""Stage native libraries for bindings/dart and prepare the proof app."""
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
# Hook target: Rust target. Flutter builds universal macOS apps and simulator
# apps for both architectures, so each needs an x64 library too.
APPLE = {
    "macos_arm64": "aarch64-apple-darwin",
    "macos_x64": "x86_64-apple-darwin",
    "ios_arm64": "aarch64-apple-ios",
    "ios_simulator_arm64": "aarch64-apple-ios-sim",
    "ios_simulator_x64": "x86_64-apple-ios",
}
# Flutter's minimum iOS version.
IOS_VERSION = "13.0"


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


def build_apple(name):
    rust = APPLE[name]
    env = dict(os.environ) | {
        # Dart and Xcode rewrite the install name, which needs room in the header.
        f"CARGO_TARGET_{rust.replace('-', '_').upper()}_RUSTFLAGS":
            "-C link-arg=-Wl,-headerpad_max_install_names"
            " -C link-arg=-Wl,-install_name,@rpath/libfatoora_ffi.dylib",
    }
    if name.startswith("ios"):
        env["IPHONEOS_DEPLOYMENT_TARGET"] = IOS_VERSION
    stage(build(rust, env) / "libfatoora_ffi.dylib", name)


def build_host():
    arch = {"x86_64": "x64", "AMD64": "x64", "aarch64": "arm64", "arm64": "arm64"}[platform.machine()]
    if platform.system() == "Darwin":
        return build_apple(f"macos_{arch}")
    system, filename = {
        "Linux": ("linux", "libfatoora_ffi.so"),
        "Windows": ("windows", "fatoora_ffi.dll"),
    }[platform.system()]
    # CI checks share one library; see .github/actions/linux-library.
    prebuilt = os.environ.get("FATOORA_PREBUILT_LIBRARY")
    stage(Path(prebuilt) if prebuilt else build() / filename, f"{system}_{arch}")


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
    parser.add_argument("--apple", choices=APPLE, action="append", default=[],
                        help="Apple target to build instead of the host, on macOS; repeatable")
    parser.add_argument("--proof-app", action="store_true", help="Only copy fixtures into the proof app")
    args = parser.parse_args()
    if args.android and not args.ndk:
        parser.error("--android requires --ndk")
    if args.proof_app:
        prepare_proof_app()
    elif args.android:
        for arch in args.android:
            build_android(arch, args.ndk)
    elif args.apple:
        for name in args.apple:
            build_apple(name)
    else:
        build_host()


if __name__ == "__main__":
    main()
