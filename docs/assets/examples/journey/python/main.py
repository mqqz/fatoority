"""One simplified invoice: create, sign, validate, report, inspect the result."""
import argparse
from datetime import datetime, timezone
import json
import os
from pathlib import Path
import sys
from uuid import uuid4

from fatoora import (Address, ChainPosition, ClearanceMode, Config, Environment, InvoiceBuilder,
                     InvoiceSigner, InvoiceSubType, InvoiceTypeKind, PaymentMeans, ProductionCsid,
                     VatCategory, ZatcaClient)
from fatoora.errors import FatooraError, IssuanceValidationError

ENVIRONMENT = Environment.NON_PRODUCTION  # Integration Sandbox only.


def required(name):
    value = os.environ.get(name, "").strip()
    if not value:
        raise ValueError(f"Set {name} first")
    return value


def save_json(path, value):
    path.write_text(json.dumps(value, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def position_after(last):
    """The place after the last invoice of this device. `last` is None if there is none."""
    return ChainPosition.first() if last is None else ChainPosition.after(int(last["counter"]), last["hash"])


def messages(items):
    result = []
    for item in items:
        with item:
            result.append({"code": item.code, "message": item.message})
    return result


def handle_response(response, output):
    with response.validation_results as results:
        summary = {
            "http_status": response.http_status,
            "outcome": response.outcome.name,
            "reporting_status": response.reporting_status,
            "validation_status": results.status,
            "info": messages(results.info_messages),
            "warnings": messages(results.warning_messages),
            "errors": messages(results.error_messages),
        }
    save_json(output / "response.json", summary)
    print(json.dumps(summary, indent=2, ensure_ascii=False))
    response.ensure_accepted()  # A successful HTTP status alone is insufficient.
    print("Sandbox reporting accepted. Keep any warnings in response.json.")


def run(input_path, submit):
    # Read credentials before creating an invoice; never write them into artifacts.
    certificate = Path(required("ZATCA_CERT_PATH")).read_text(encoding="utf-8")
    key = Path(required("ZATCA_KEY_PATH")).read_text(encoding="utf-8")
    token, secret = (required("ZATCA_TOKEN"), required("ZATCA_SECRET")) if submit else (None, None)
    data = json.loads(Path(input_path).read_text(encoding="utf-8"))
    seller = data["seller"]
    invoice_uuid = uuid4()
    output = Path("runs") / str(invoice_uuid)
    output.mkdir(parents=True, exist_ok=False)
    print(f"Artifacts: {output}")
    state = {"uuid": str(invoice_uuid), "invoice_id": data["invoice_id"], "stage": "create", "submitted": False}
    save_json(output / "state.json", state)
    try:
        if "last_invoice" not in data:
            raise ValueError("Missing input field: last_invoice")
        position = position_after(data["last_invoice"])
        state["invoice_counter"] = str(position.invoice_counter)
        address = Address(
            "SA", seller["city"], seller["street"], seller["building_number"], seller["postal_code"],
            district=seller["district"], additional_number=seller["additional_number"],
        )
        with InvoiceBuilder(
            InvoiceTypeKind.TAX, InvoiceSubType.SIMPLIFIED,
            id=data["invoice_id"],
            uuid=invoice_uuid,
            issue_datetime=datetime.now(timezone.utc),
            currency="SAR",
            chain_position=position,
            vat_category=VatCategory.STANDARD,
        ) as builder:
            (builder
                .set_seller(seller["name"], address=address, vat_id=seller["vat_id"],
                            other_id=seller["crn"], other_id_scheme="CRN")
                .add_payment_means(PaymentMeans("10"))
                .add_line_item("دفتر", "2", "PCE", "50", "15", VatCategory.STANDARD))
            with builder.build() as invoice, InvoiceSigner.from_pem(certificate, key) as signer:
                (output / "invoice.xml").write_text(invoice.xml, encoding="utf-8")
                print("Created: SAR 100 net + SAR 15 VAT = SAR 115 payable")
                state["stage"] = "sign"
                with invoice.sign(signer) as signed:
                    signed_xml = signed.xml
                    (output / "signed.xml").write_text(signed_xml, encoding="utf-8")
                    state["invoice_hash"] = signed.invoice_hash
                    state["stage"] = "validate"
                    try:
                        report = signed.validate_for_issuance(position).report
                    except IssuanceValidationError as error:
                        save_json(output / "validation.json", error.details)  # Every finding, and the report.
                        raise ValueError(f"{error.message}; inspect validation.json. Nothing was submitted.") from error
                    save_json(output / "validation.json", report.to_dict())
                    print("Local validation passed; inspect validation.json for warnings")
                    if not submit:
                        state["stage"] = "local_only"
                        print("Local run complete. No reporting request sent. Use --submit with sandbox credentials.")
                        return
                    state["stage"] = "report"
                    state["submitted"] = True  # Attempted; outcome may be unknown if the connection fails.
                    save_json(output / "state.json", state)
                    with ProductionCsid(ENVIRONMENT, token=token, secret=secret) as credentials, \
                            Config(ENVIRONMENT) as config, ZatcaClient(config) as client:
                        with client.report_simplified_invoice(signed, credentials, clearance=ClearanceMode.DISABLED, accept_language="en") as response:
                            handle_response(response, output)
                    state["stage"] = "accepted"
    except Exception as error:
        state["error_type"] = type(error).__name__
        if isinstance(error, FatooraError):
            save_json(output / "error.json", {"code": error.code, "details": error.details})
        raise
    finally:
        save_json(output / "state.json", state)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--input", default="input.json")
    parser.add_argument("--submit", action="store_true", help="Report to the Integration Sandbox")
    args = parser.parse_args()
    try:
        run(args.input, args.submit)
    except Exception as error:
        print(f"Stopped: {error}", file=sys.stderr)
        print("No automatic retry. Inspect saved artifacts before another run.", file=sys.stderr)
        sys.exit(1)
