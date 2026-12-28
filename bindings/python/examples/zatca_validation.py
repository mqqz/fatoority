from pathlib import Path

invoice_xml_path = (
    Path(__file__).resolve().parents[3]
    / "fatoora-core/tests/fixtures/sdk-parity/cases/standard-invoice/input.xml"
)

# --8<-- [start:example]
from fatoora import ChainPosition, validate_zatca

report = validate_zatca(
    invoice_xml_path.read_text(),
    # This sample has the hash of a first invoice. For a later one, use the hash you stored.
    previous_invoice_hash=ChainPosition.first().previous_invoice_hash,
    evaluated_at="2026-09-23T12:00:00+03:00",
)
assert report.is_valid
for stage in report.stages:
    for finding in stage.findings:
        print(stage.stage.value, finding.severity.value, finding.code, finding.message)
# --8<-- [end:example]
