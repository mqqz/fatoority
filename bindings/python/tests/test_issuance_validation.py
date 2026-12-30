"""The strict local check of a signed invoice before it is issued."""
from __future__ import annotations

import copy
import json
from datetime import datetime, timedelta, timezone
from pathlib import Path
import pickle

import pytest

from fatoora import (ChainPosition, ErrorKind, InvalidInputError, IssuanceOutcome, IssuanceReport,
                     IssuanceValidationError, LocallyValidatedInvoice, Severity, SignedInvoice, ValidationError,
                     ValidationLayer, validate_zatca)

FIXTURE = Path(__file__).resolve().parents[3] / "fatoora-core/tests/fixtures/issuance/first-invoice.xml"
XML = FIXTURE.read_bytes().decode()
TIME = datetime(2026, 9, 23, 12, tzinfo=timezone(timedelta(hours=3)))


def test_success_keeps_the_exact_invoice_and_its_evidence():
    signed = SignedInvoice.from_xml(XML)
    first = ChainPosition.first()
    with signed.validate_for_issuance(first, evaluated_at=TIME) as validated:
        invoice, report, warnings = validated.invoice, validated.report, validated.warnings
    assert invoice.xml == XML
    assert isinstance(report, IssuanceReport) and report.outcome is IssuanceOutcome.PASSED
    profile = report.profile_report
    assert profile == validate_zatca(XML, previous_invoice_hash=first.previous_invoice_hash, evaluated_at=TIME)
    assert profile.is_valid and profile.evaluated_at == TIME and profile.profile
    assert warnings and warnings == report.warnings == report.findings and not report.errors
    # One record to store, with the verdict on the whole run.
    assert report.to_dict() == {"schema_version": 1, "outcome": "passed", "profile_report": profile.to_dict(),
                                "additional_findings": []}
    assert json.loads(report.to_json()) == report.to_dict()
    with pytest.raises(InvalidInputError, match="closed"):
        validated.report
    # Text works as well, and the current time is the default.
    assert signed.validate_for_issuance(first, evaluated_at=TIME.isoformat()).report == report
    assert signed.validate_for_issuance(first).report.outcome is IssuanceOutcome.PASSED


def test_any_error_raises_with_every_finding():
    signed = SignedInvoice.from_xml(XML)
    with pytest.raises(IssuanceValidationError, match="PIH_MISMATCH, ICV_MISMATCH") as caught:
        signed.validate_for_issuance(ChainPosition.after_invoice(signed), evaluated_at=TIME)
    error = caught.value
    assert isinstance(error, ValidationError) and error.kind is ErrorKind.VALIDATION
    assert [(f.layer, f.code) for f in error.findings if f.severity is Severity.ERROR] == [
        (ValidationLayer.PREVIOUS_INVOICE_HASH, "PIH_MISMATCH"), (ValidationLayer.INVOICE_COUNTER, "ICV_MISMATCH")]
    report = error.report
    assert report.outcome is IssuanceOutcome.REJECTED and report.findings == error.findings
    assert [f.code for f in report.errors] == ["PIH_MISMATCH", "ICV_MISMATCH"]
    assert report.profile_report.findings == error.findings[:-1]
    assert [f.code for f in report.additional_findings] == ["ICV_MISMATCH"]
    assert report.profile_report.is_complete and not report.profile_report.is_valid
    # The details of every other binding, as data.
    assert error.details["type"] == "issuance_validation"
    assert [f["code"] for f in error.details["findings"]] == [f.code for f in error.findings]
    assert error.details["report"] == error.report.to_dict()
    # A worker process sends its exceptions as pickles.
    for same in (pickle.loads(pickle.dumps(error)), copy.copy(error)):
        assert type(same) is IssuanceValidationError and str(same) == str(error)
        assert (same.findings, same.report, same.details) == (error.findings, error.report, error.details)

    expired = TIME.replace(year=2030)
    with pytest.raises(IssuanceValidationError) as caught:
        signed.validate_for_issuance(ChainPosition.first(), evaluated_at=expired)
    last = caught.value.findings[-1]
    assert (last.layer, last.code) == (ValidationLayer.CERTIFICATE, "CERTIFICATE_EXPIRED")
    # A certificate is not valid half a second after its end.
    late = datetime(2029, 1, 9, 9, 19, 30, 500_000, tzinfo=timezone.utc)
    with pytest.raises(IssuanceValidationError) as fraction:
        signed.validate_for_issuance(ChainPosition.first(), evaluated_at=late)
    assert fraction.value.report.profile_report.evaluated_at == late
    assert validate_zatca(XML, evaluated_at=late).evaluated_at == late
    # The profile is satisfied, so only the report of the run says why issuance failed.
    report = caught.value.report
    assert report.profile_report.is_valid and report.outcome is IssuanceOutcome.REJECTED
    assert report.to_dict()["outcome"] == "rejected"
    assert [f["code"] for f in report.to_dict()["additional_findings"]] == ["CERTIFICATE_EXPIRED"]


def test_arguments_are_checked():
    signed = SignedInvoice.from_xml(XML)
    with pytest.raises(TypeError):
        signed.validate_for_issuance()
    with pytest.raises(TypeError):
        signed.validate_for_issuance(None)
    with pytest.raises(ValueError, match="timezone-aware"):
        signed.validate_for_issuance(ChainPosition.first(), evaluated_at=datetime(2026, 9, 23))
    with pytest.raises(InvalidInputError, match="RFC 3339"):
        signed.validate_for_issuance(ChainPosition.first(), evaluated_at="yesterday")


def test_only_the_check_creates_a_validated_invoice():
    with pytest.raises(TypeError, match="validate_for_issuance"):
        LocallyValidatedInvoice()
    validated = SignedInvoice.from_xml(XML).validate_for_issuance(ChainPosition.first(), evaluated_at=TIME)
    with pytest.raises(TypeError):
        pickle.dumps(validated)
