# Send your first sandbox invoice

Source: https://docs.fatoority.com/python/guides/sandbox-walkthrough/

You run one program that creates an invoice for SAR 115, signs it, checks it and
sends it to ZATCA's test system. First you run it offline, then for real.

## 1. Download the project

[Download the Python project](https://docs.fatoority.com/assets/examples/journey/python.zip)

Extract it into an empty folder, open a terminal there, and prepare it:

```sh
python -m venv .venv
source .venv/bin/activate        # Windows: .venv\Scripts\activate
pip install -r requirements.txt
```

**Read the program**

```python
"""One simplified invoice: create, sign, validate, report, inspect the result."""
import argparse
from datetime import datetime, timezone
import json
import os
from pathlib import Path
import sys
from uuid import uuid4

from fatoora import (Address, ChainPosition, Config, Environment, InvoiceBuilder,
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
    # Read credentials before creating an invoice; never
    # write them into artifacts.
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
                        save_json(output / "validation.json", error.report.to_dict())  # The same shape as below.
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
                            ZatcaClient(Config(ENVIRONMENT)) as client:
                        with client.report_simplified_invoice(signed, credentials, accept_language="en") as response:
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

```

## 2. Run it offline

Use the public practice certificate first. Nothing is sent.

```sh
curl -O https://docs.fatoority.com/assets/examples/certificate.pem
curl -O https://docs.fatoority.com/assets/examples/private-key.pem
```

**Linux, macOS**

```sh
export ZATCA_CERT_PATH=certificate.pem
export ZATCA_KEY_PATH=private-key.pem
python main.py
```

**PowerShell**

```powershell
$env:ZATCA_CERT_PATH = "certificate.pem"
$env:ZATCA_KEY_PATH = "private-key.pem"
python main.py
```

You should see:

```text
Artifacts: runs/<uuid>
Created: SAR 100 net + SAR 15 VAT = SAR 115 payable
Local validation passed; inspect validation.json for warnings
Local run complete. No reporting request sent. Use --submit with sandbox credentials.
```

The invoice is in `runs/<uuid>/signed.xml`.

If a check fails, for example because the VAT number is not the one in the certificate, the program
stops and prints the code of each error. `runs/<uuid>/validation.json` has
the same report as for an invoice that passed, now with the `outcome` `rejected`.

## 3. Get sandbox credentials

Follow [get credentials](https://docs.fatoority.com/python/guides/api/#get-credentials) with the sandbox. You end up with:

| You need | Where it comes from |
| --- | --- |
| Token | `binarySecurityToken` in the final response |
| Secret | `secret` in the final response |

ZATCA's [Developer Portal manual](https://www.zatca.gov.sa/en/E-Invoicing/SystemsDevelopers/ComplianceEnablementToolbox/Documents/Developer%20Portal%20User%20Manual.pdf)
(PDF) shows the portal's screens.

Keep the practice certificate and key. The sandbox does not issue a final certificate for your own
key: everyone gets this sample, so only its key can sign. In simulation and production you
[sign with the certificate in your credentials](https://docs.fatoority.com/python/guides/api/#use-the-certificate).

## 4. Send it to ZATCA

Set the token and secret:

**Linux, macOS**

```sh
export ZATCA_TOKEN='...'
export ZATCA_SECRET='...'
python main.py --submit
```

**PowerShell**

```powershell
$env:ZATCA_TOKEN = '...'
$env:ZATCA_SECRET = '...'
python main.py --submit
```

When ZATCA accepts the invoice, the last line is:

```text
Sandbox reporting accepted. Keep any warnings in response.json.
```

ZATCA's full response is in `response.json`, next to the invoice. For anything else,
see [what each result means](https://docs.fatoority.com/python/guides/api/#read-the-result) and
[common errors](https://docs.fatoority.com/python/guides/troubleshooting/).

## Send another one

Before the next run, change `input.json`:

- `invoice_id`: a new number
- `last_invoice`: the counter and hash of the last invoice, from `state.json` of the last run:

    ```json
    "last_invoice": { "counter": "1", "hash": "..." }
    ```

In a real application your database does this for you.

## What the sandbox cannot show

The sandbox checks the form of your requests but keeps no state about your devices or invoices, so
some of your code never runs there. Test these parts in [simulation](https://docs.fatoority.com/python/guides/go-live/) before production.

| | The sandbox | Expected in simulation and production | So you cannot test here |
| --- | --- | --- | --- |
| The same invoice twice | Accepts it again, as if it were new | Return HTTP 208 for a clearance and HTTP 409 for a report of a simplified invoice, for 24 hours | What your code does with a [duplicate](https://docs.fatoority.com/python/reference/send-again/), and sending an invoice again after a lost response |
| The cleared invoice | Has the public sample certificate, and a signature that is not from its key | Has ZATCA's signature | [Checking the signature](https://docs.fatoority.com/python/reference/cleared-invoices/) of a cleared invoice. It always fails here. Matching it with your invoice works. |
| The production certificate | The same sample for everyone, whatever key your CSR has | A certificate for the key of your CSR | Signing with your own key and the certificate from your credentials |
| A renewal | Returns the final credentials at once | Returns HTTP 428 with compliance credentials. You run the compliance checks and then ask for the final ones. | The [steps of a renewal](https://docs.fatoority.com/python/reference/credentials/#renewal) |
| An old invoice | A simplified invoice with an issue time 30 hours ago got no warning | Warn with `BR-KSA-98` after 24 hours | That your invoices arrive in time |

The first column is what we saw in sandbox calls with synthetic data in December 2026. ZATCA can change
the sandbox, and does not document these points. The second column is from ZATCA's documents and
announcements, not from calls of our own. The announcement about duplicates only names production. The pages on
[cleared invoices](https://docs.fatoority.com/development/cleared-invoice-evidence/), [renewals](https://docs.fatoority.com/development/renewal-evidence/)
and [credentials](https://docs.fatoority.com/development/binary-security-token-evidence/) have the sources.

## Next

- [Clear a standard (B2B) invoice](https://docs.fatoority.com/python/guides/api/#clear-a-standard-invoice)
- [Go live](https://docs.fatoority.com/python/guides/go-live/)
