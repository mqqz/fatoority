#!/usr/bin/env python3
"""Build the WASM artifact and stage npm license notices. Generate bindings separately."""
from pathlib import Path
import os
import shutil
import subprocess
import sys
ROOT = Path(__file__).resolve().parents[1]
subprocess.run(['cargo', 'build', '--locked', '--profile', 'wasm-release', '-p', 'fatoora-ffi', '--target', 'wasm32-unknown-unknown'], cwd=ROOT, check=True)
target = Path(os.environ.get('CARGO_TARGET_DIR', ROOT / 'target'))
if not target.is_absolute():
    target = ROOT / target
wasm = ROOT / 'bindings/js/fatoora_ffi.wasm'
built = target / 'wasm32-unknown-unknown/wasm-release/fatoora_ffi.wasm'
subprocess.run(['node', str(ROOT / 'bindings/js/node_modules/binaryen/bin/wasm-opt'), '-Oz', '--enable-bulk-memory', '--enable-nontrapping-float-to-int', str(built), '-o', str(wasm)], check=True)
subprocess.run(['node', str(ROOT / 'bindings/js/check-wasm-imports.mjs'), str(wasm)], check=True)
subprocess.run([sys.executable, str(ROOT / 'scripts/check_wasm_size.py'), str(wasm)], check=True)
for name in ('LICENSE-MIT', 'LICENSE-APACHE', 'THIRD_PARTY_NOTICES.md'):
    shutil.copyfile(ROOT / name, ROOT / 'bindings/js' / name)

notices = ROOT / 'bindings/js/licenses/zatca'
notices.mkdir(parents=True, exist_ok=True)
for name in ('LICENSE-LGPL-3.0.txt', 'LICENSE-GPL-3.0.txt', 'NOTICE.md'):
    shutil.copyfile(ROOT / 'fatoora-core/tests/fixtures/business-rules' / name, notices / name)
