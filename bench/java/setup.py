"""Build the Java benchmark using a locally downloaded official SDK (ZIP or directory)."""

import argparse
import base64
import hashlib
import json
import os
import platform
import re
import shutil
import subprocess
import tempfile
from pathlib import Path
from zipfile import ZipFile

ROOT = Path(__file__).resolve().parents[2]
DEFAULT_WORK = ROOT / "dist/benchmarks/java"
FIXTURES = ROOT / "fatoora-core/tests/fixtures/sdk-parity"
VERSION = "238-R3.4.8"
JAR = f"zatca-einvoicing-sdk-{VERSION}.jar"
# Same checksum-pinned jar as scripts/sdk_parity.py.
JAR_SHA256 = "48abeb828d453ef6fafba792fddbbb2701da5c7018c24bde918853e80ff5d530"
REQUIRED = (
    JAR,
    "Data/Schemas/xsds/UBL2.1/xsd/maindoc/UBL-Invoice-2.1.xsd",
    "Data/Rules/Schematrons/CEN-EN16931-UBL.xsl",
    "Data/Rules/Schematrons/20210819_ZATCA_E-invoice_Validation_Rules.xsl",
)
PIH = re.compile(
    r"<cbc:ID>PIH</cbc:ID>\s*<cac:Attachment>\s*<cbc:EmbeddedDocumentBinaryObject[^>]*>([^<]+)<"
)


def sdk_files(source):
    """Yield (relative path, bytes reader) for the jar and Data/{Schemas,Rules}."""
    def wanted(parts):
        if parts[-2:] == ("Apps", JAR):
            return JAR
        for index, part in enumerate(parts[:-1]):
            if part == "Data" and parts[index + 1] in ("Schemas", "Rules"):
                return "/".join(parts[index:])
        return None

    if source.is_dir():
        for path in sorted(source.rglob("*")):
            if path.is_file() and (relative := wanted(path.relative_to(source).parts)):
                yield relative, path.read_bytes
    else:
        with ZipFile(source) as archive:
            for name in archive.namelist():
                if not name.endswith("/") and (relative := wanted(tuple(name.split("/")))):
                    yield relative, lambda name=name: archive.read(name)


def prepare_sdk(source, work):
    """Validate a fresh copy, then discard the previous SDK and build outputs."""
    with tempfile.TemporaryDirectory(prefix="sdk-", dir=work) as temporary:
        staged = Path(temporary)
        for relative, read in sdk_files(source):
            path = (staged / relative).resolve()
            if not path.is_relative_to(staged.resolve()):
                raise ValueError(f"SDK path escapes destination: {relative}")
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(read())
        for relative in REQUIRED:
            if not (staged / relative).is_file():
                raise ValueError(f"Incomplete official SDK: missing {relative}")
        digest = hashlib.sha256((staged / JAR).read_bytes()).hexdigest()
        if digest != JAR_SHA256:
            raise ValueError(f"Unexpected {JAR} checksum {digest}; expected {JAR_SHA256}")
        # Results are intentionally retained.
        for name in ("official", "build", "config", "native"):
            path = work / name
            if path.is_symlink():
                path.unlink()
            elif path.exists():
                shutil.rmtree(path)
        staged.rename(work / "official")
    return work / "official"


def write_config(work, official):
    """Point the SDK validator at the fixture certificate and predecessor hash."""
    pihs = {
        match.group(1).strip()
        for kind in ("simplified", "standard")
        if (match := PIH.search((FIXTURES / f"cases/{kind}-invoice/input.xml").read_text()))
    }
    if len(pihs) != 1:
        raise ValueError("Benchmark fixtures must share one predecessor hash")
    config = work / "config"
    config.mkdir()
    credentials = FIXTURES / "credentials"
    (config / "cert.pem").write_text(base64.b64encode((credentials / "certificate.der").read_bytes()).decode())
    (config / "private-key.pem").write_text(base64.b64encode((credentials / "private-key.der").read_bytes()).decode())
    (config / "pih.txt").write_text(pihs.pop())
    (config / "usage.txt").write_text("")
    (config / "input").mkdir()
    paths = {
        "xsdPath": official / REQUIRED[1],
        "enSchematron": official / REQUIRED[2],
        "zatcaSchematron": official / REQUIRED[3],
        "certPath": config / "cert.pem",
        "privateKeyPath": config / "private-key.pem",
        "pihPath": config / "pih.txt",
        "inputPath": config / "input",
        "usagePathFile": config / "usage.txt",
    }
    (config / "config.json").write_text(json.dumps({k: str(v) for k, v in paths.items()}, indent=2) + "\n")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("sdk", type=Path, help="official Java SDK ZIP or extracted directory")
    parser.add_argument("--work-dir", type=Path, default=DEFAULT_WORK)
    args = parser.parse_args()
    if platform.system() != "Linux" or platform.machine() != "x86_64":
        parser.error("This harness currently supports Linux x86_64 only.")
    work = args.work_dir.resolve()
    work.mkdir(parents=True, exist_ok=True)
    try:
        official = prepare_sdk(args.sdk.expanduser().resolve(), work)
        write_config(work, official)
    except ValueError as error:
        parser.error(str(error))

    subprocess.run(["cargo", "build", "--release", "-p", "fatoora-ffi", "--locked"], cwd=ROOT, check=True)
    metadata = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--no-deps", "--format-version", "1"], cwd=ROOT, text=True
    ))
    native = work / "native"
    native.mkdir()
    shutil.copy(Path(metadata["target_directory"]) / "release/libfatoora_ffi.so", native)
    # Gradle needs JDK 17+ (JAVA_HOME); the harness itself targets Java 11.
    subprocess.run(
        [str(ROOT / "bindings/kotlin/gradlew"), "-p", str(ROOT / "bench/java"), "--quiet",
         f"-PbenchWork={work}", "installDist"],
        cwd=ROOT, env=dict(os.environ), check=True,
    )
    print(f"Ready: python3 bench/java/run.py --work-dir {work}")


if __name__ == "__main__":
    main()
