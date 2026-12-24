#!/usr/bin/env python3
"""Use an assembled Dart package from a new project, without Rust or this checkout."""
import argparse
import os
from pathlib import Path
import platform
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
FIXTURES = ROOT / "fatoora-core/tests/fixtures"
MAIN = """\
import 'dart:io';

import 'package:fatoority/fatoority.dart';
import 'package:consumer/proof.dart';

Future<void> main(List<String> args) async {
  final fixtures = args.single;
  final invoice = File('$fixtures/invoice.xml').readAsStringSync();
  print(runProof(
    invoiceXml: invoice,
    csrProperties: File('$fixtures/csr.properties').readAsStringSync(),
    certificateDer: File('$fixtures/certificate.der').readAsBytesSync(),
    privateKeyDer: File('$fixtures/private-key.der').readAsBytesSync(),
  ));
  final report = await Xml.validateZatcaAsync(invoice);
  if (report.stages.isEmpty) throw StateError('no background report');
  print('CONSUMER PASS');
}
"""


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("package", type=Path, help="Output directory of package_dart.py")
    args = parser.parse_args()
    dart = shutil.which("dart")
    if not dart:
        parser.error("dart is not on PATH")
    if platform.system() == "Windows":
        # PATHEXT gives dart.EXE, and Dart's hook runner looks for a lowercase .exe.
        dart = Path(dart).with_suffix(".exe")
    library = {"Linux": "libfatoora_ffi.so", "Darwin": "libfatoora_ffi.dylib",
               "Windows": "fatoora_ffi.dll"}[platform.system()]
    with tempfile.TemporaryDirectory(prefix="fatoora-dart-consumer-") as directory:
        consumer = Path(directory).resolve() / "app"
        fixtures = consumer / "fixtures"
        for name in ("bin", "lib", "fixtures"):
            (consumer / name).mkdir(parents=True)
        (consumer / "pubspec.yaml").write_text(
            "name: consumer\npublish_to: none\nenvironment:\n  sdk: ^3.10.0\ndependencies:\n"
            f"  fatoority:\n    path: '{args.package.resolve().as_posix()}'\n")
        (consumer / "bin/main.dart").write_text(MAIN)
        shutil.copyfile(ROOT / "bindings/dart/android_proof/lib/proof.dart", consumer / "lib/proof.dart")
        for name, source in {
            "invoice.xml": "sdk-parity/cases/simplified-invoice/input.xml",
            "certificate.der": "sdk-parity/credentials/certificate.der",
            "private-key.der": "sdk-parity/credentials/private-key.der",
            "csr.properties": "csr-configs/csr-config-example-EN.properties",
        }.items():
            shutil.copyfile(FIXTURES / source, fixtures / name)

        def run(*command):
            output = subprocess.run([str(part) for part in command], cwd=consumer, check=True,
                                    stdout=subprocess.PIPE, text=True).stdout
            print(output, end="")
            return output

        run(dart, "pub", "get")
        if "CONSUMER PASS" not in run(dart, "run", "bin/main.dart", fixtures):
            raise SystemExit("The consumer did not finish under `dart run`")
        # A compiled app must carry its own library and only that one.
        run(dart, "build", "cli", "--output", "out")
        bundled = [path for path in (consumer / "out").rglob("*fatoora_ffi*") if path.is_file()]
        if [path.name for path in bundled] != [library]:
            raise SystemExit(f"Unexpected bundled libraries: {bundled}")
        moved = consumer.parent / "deployed"
        shutil.move(consumer / "out", moved)
        shutil.rmtree(consumer / ".dart_tool")
        program = next(path for path in moved.rglob("bin/*") if path.is_file() and path.stem in ("main", "consumer"))
        if os.name != "nt" and not os.access(program, os.X_OK):
            raise SystemExit(f"{program} is not executable")
        if "CONSUMER PASS" not in run(program, fixtures):
            raise SystemExit("The compiled consumer did not finish")
    print("Isolated Dart package consumer passed")


if __name__ == "__main__":
    main()
