"""Measure warm calls and fresh processes; leave historical results untouched."""

import argparse
import hashlib
import json
import os
import platform
import statistics
import subprocess
import time
from pathlib import Path

from setup import DEFAULT_WORK, FIXTURES, JAR, ROOT


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--work-dir", type=Path, default=DEFAULT_WORK)
    parser.add_argument("--output-dir", type=Path)
    args = parser.parse_args()
    work = args.work_dir.resolve()
    output = (args.output_dir or work / "results").resolve()
    output.mkdir(parents=True, exist_ok=True)
    java = os.environ.get("JAVA", "java")
    lib = work / "build/install/fatoora-java-bench/lib"
    if not lib.is_dir():
        parser.error("Build first with bench/java/setup.py.")
    env = dict(os.environ, SDK_CONFIG=str(work / "config/config.json"),
               FATOORA_BENCH_FIXTURES=str(FIXTURES))
    env.pop("JAVA_TOOL_OPTIONS", None)
    # The official SDK supports Java 11-14 and needs the native SunEC curves.
    command = [java, "-Djdk.sunec.disableNative=false", "-Dlog4j2.hostName=localhost",
               f"-Djna.library.path={work / 'native'}", "-cp", f"{lib}/*", "Bench"]
    with (output / "final-results.log").open("w") as log:
        for kind in ("simplified", "standard"):
            for operation in ("hash", "sign", "validate"):
                for implementation in ("official", "ours"):
                    subprocess.run(command + [kind, implementation, operation],
                                   cwd=work, env=env, stdout=log, stderr=log, check=True)
                    print(kind, operation, implementation, flush=True)
    rows = []
    for operation in ("hash", "sign", "validate"):
        samples = {implementation: [] for implementation in ("official", "ours")}
        for _ in range(5):
            for implementation, values in samples.items():
                start = time.perf_counter()
                subprocess.run(command + ["cold", implementation, operation],
                               cwd=work, env=env, capture_output=True, text=True, check=True)
                values.append((time.perf_counter() - start) * 1000)
        for implementation, values in samples.items():
            rows.append(dict(op=operation, impl=implementation,
                             process_wall_ms=values, median_ms=statistics.median(values)))
        print("cold", operation, flush=True)
    (output / "cold-results.json").write_text(json.dumps(rows, indent=2) + "\n")
    version = subprocess.run([java, "-version"], capture_output=True, text=True, check=True)
    metadata = {
        "head": subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip(),
        "platform": platform.platform(),
        "java": version.stderr.strip().splitlines(),
        "rustc": subprocess.check_output(["rustc", "--version"], text=True).strip(),
    }
    for name, path in {
        "official_jar": work / "official" / JAR,
        "native": work / "native/libfatoora_ffi.so",
    }.items():
        metadata[name + "_sha256"] = hashlib.sha256(path.read_bytes()).hexdigest()
    (output / "metadata.json").write_text(json.dumps(metadata, indent=2) + "\n")
    print(f"Results: {output}")


if __name__ == "__main__":
    main()
