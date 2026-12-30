from __future__ import annotations

import runpy
import subprocess
import sys
from pathlib import Path


RECOVERY = Path(__file__).resolve().parents[3] / "docs/assets/examples/python/recovery.py"
EXAMPLES_DIR = Path(__file__).resolve().parents[1] / "examples"


def test_doc_examples_run() -> None:
    examples = sorted(EXAMPLES_DIR.glob("*.py"))
    assert examples, "expected Python doc examples to exist"
    for example in examples:
        # The HTTP examples are covered by the local gateway response tests.
        if example.name in ("api.py", "api_async.py"):
            continue
        runpy.run_path(str(example), run_name="__main__")


def test_recovery_example_reads_a_stored_response_after_a_restart(tmp_path) -> None:
    outputs = [
        subprocess.run([sys.executable, str(RECOVERY)], cwd=tmp_path, capture_output=True, text=True, check=True).stdout
        for _ in range(2)
    ]
    assert outputs == ["Stored the answer. Run this again to read it.\n", "Outcome: ACCEPTED\nWarning: BR-KSA-98\n"]


def test_recovery_example_gives_no_outcome_for_an_answer_that_broke_off(tmp_path) -> None:
    command = [sys.executable, str(RECOVERY)]
    subprocess.run(command, cwd=tmp_path, capture_output=True, check=True)
    for details, problem in [('["REPORTING", 200, false, null, null]', "the body is incomplete"),
                             ('["REPORTING", 200, false, 16, null]', "is larger than 16 bytes")]:
        (tmp_path / "response.txt").write_text(details)
        second = subprocess.run(command, cwd=tmp_path, capture_output=True, text=True)
        assert second.returncode == 1 and "Outcome" not in second.stdout and "NetworkError" in second.stderr
        assert problem in second.stderr
