#!/usr/bin/env python3
"""Check a built Flutter proof app bundles one correct library, then run it."""
import argparse
import json
import os
from pathlib import Path
import plistlib
import subprocess
import tempfile
import time

APP = Path(__file__).resolve().parents[1] / "bindings/dart/android_proof"
FRAMEWORK = "Frameworks/fatoora_ffi.framework"
# Platform: (build output, library inside it, architectures or None, program inside it)
APPS = {
    "linux": ("build/linux/x64/release/bundle", "lib/libfatoora_ffi.so", None, "fatoora_proof"),
    "windows": ("build/windows/x64/runner/Release", "fatoora_ffi.dll", None, "fatoora_proof.exe"),
    "macos": ("build/macos/Build/Products/Release/fatoora_proof.app/Contents",
              f"{FRAMEWORK}/Versions/A/fatoora_ffi", {"arm64", "x86_64"}, "MacOS/fatoora_proof"),
    # A device app cannot run in CI.
    "ios": ("build/ios/iphoneos/Runner.app", f"{FRAMEWORK}/fatoora_ffi", {"arm64"}, None),
    "ios-simulator": ("build/ios/iphonesimulator/Runner.app", f"{FRAMEWORK}/fatoora_ffi", None, None),
}


def simulator_command(app):
    """Install the app on a booted simulator and return the commands that run it and read its log."""
    devices = json.loads(subprocess.check_output(["xcrun", "simctl", "list", "devices", "available", "-j"]))
    device = next(d["udid"] for runtime, found in sorted(devices["devices"].items(), reverse=True)
                  if "iOS" in runtime for d in found if d["name"].startswith("iPhone"))
    subprocess.run(["xcrun", "simctl", "boot", device], check=False)
    subprocess.run(["xcrun", "simctl", "bootstatus", device, "-b"], check=True, timeout=600)
    subprocess.run(["xcrun", "simctl", "install", device, str(app)], check=True)
    identifier = plistlib.loads((app / "Info.plist").read_bytes())["CFBundleIdentifier"]
    # iOS sends Dart's print to the system log, and the proof's result file never appears.
    return (["xcrun", "simctl", "launch", "--console-pty", device, identifier],
            ["xcrun", "simctl", "spawn", device, "log", "show", "--last", "5m",
             "--style", "compact", "--predicate", 'process == "Runner"'])


def run(command, seconds, system_log=None):
    """Start the app, wait for its result, and stop it. It has no exit of its own."""
    with tempfile.TemporaryDirectory() as directory:
        result, log = Path(directory) / "result.txt", Path(directory) / "log.txt"
        with log.open("wb") as output:
            process = subprocess.Popen(command, stdout=output, stderr=subprocess.STDOUT,
                                       env=dict(os.environ) | {"FATOORA_PROOF_FILE": str(result)})
            try:
                deadline = time.monotonic() + seconds
                while time.monotonic() < deadline:
                    printed = log.read_text(errors="replace")
                    if system_log:
                        printed += subprocess.run(system_log, stdout=subprocess.PIPE, text=True,
                                                  errors="replace", timeout=120).stdout
                    if result.exists() and (text := result.read_text()):
                        return text
                    for line in printed.splitlines():
                        if "FATOORA_PROOF " in line:
                            return line[line.index("FATOORA_PROOF "):]
                    if process.poll() is not None:
                        break
                    time.sleep(0.5)
            finally:
                process.kill()
                process.wait()
        raise SystemExit(f"No result (exit {process.returncode}):\n{printed}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("platform", choices=APPS)
    args = parser.parse_args()
    output, library, architectures, program = APPS[args.platform]
    app = APP / output
    found = {path.resolve() for path in app.rglob("*fatoora_ffi*") if path.is_file()}
    if found != {(app / library).resolve()}:
        raise SystemExit(f"Expected only {library} in {app}, found {sorted(map(str, found))}")
    if architectures:
        actual = set(subprocess.check_output(["lipo", "-archs", str(app / library)], text=True).split())
        if actual != architectures:
            raise SystemExit(f"{library} is built for {sorted(actual)}")
    print(f"{args.platform}: bundles {library}")
    system_log = None
    if args.platform == "ios-simulator":
        command, system_log = simulator_command(app)
    elif program:
        command = [str(app / program)]
    else:
        return
    line = run(command, 180, system_log)
    print(line)
    if not line.startswith("FATOORA_PROOF PASS "):
        raise SystemExit("The proof app failed")


if __name__ == "__main__":
    main()
