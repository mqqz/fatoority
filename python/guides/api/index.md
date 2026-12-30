# Report and clear invoices

Source: https://docs.fatoority.com/python/guides/api/

A simplified (B2C) invoice is **reported** within 24 hours. A standard (B2B)
invoice is **cleared** before the buyer gets it. Both need credentials.

You need [a project with the package installed](https://docs.fatoority.com/python/#set-up-a-project) and
[a signed invoice](https://docs.fatoority.com/python/guides/invoice-signing/) saved as `signed.xml`. It must be signed
with the certificate that belongs to your credentials.

## Get credentials

You do this once per device.

1. [Create a CSR and private key](https://docs.fatoority.com/python/guides/csr/).
   To read the saved files again, use
   `Csr.from_pem` and `SigningKey.from_pem`.
2. Get a one-time password (OTP) from the Fatoora portal. In the sandbox, use the
   one in the [developer portal](https://sandbox.zatca.gov.sa/IntegrationSandbox).
3. Exchange both for temporary credentials. Sign your sample invoices with the
   certificate in them, send the samples, and ask for the final credentials:

```python
def onboard(client: ZatcaClient, csr: Csr, key: SigningKey, otp: str,
            samples: list[FinalizedInvoice]) -> ProductionCsid:
    compliance = client.request_compliance_csid(csr, otp)
    signer = InvoiceSigner(compliance.certificate, key)
    for sample in samples:
        client.check_invoice_compliance(sample.sign(signer), compliance).ensure_accepted()
    return client.request_production_csid(compliance)
```

Send one sample of each document your CSR allows: invoice, credit note and debit
note, for simplified and for standard invoices. Keep the key and the final token and
secret in a secret store.

## Sign with your certificate

The token of your credentials holds your certificate, so you do not need to store it
separately. Real invoices need the certificate of the **final** credentials:

```python
def signer(credentials: ProductionCsid, key: SigningKey) -> InvoiceSigner:
    """Sign real invoices with the certificate in the final credentials."""
    certificate = credentials.certificate
    print("Renew before", certificate.not_after)
    return InvoiceSigner(certificate, key)
```

A key that does not belong to the certificate is an error. If the key is in an HSM or KMS,
[use the certificate to sign there](https://docs.fatoority.com/python/guides/external-signing/) instead of creating a signer.

**The sandbox gives everyone the same final certificate**

The final certificate in the sandbox is ZATCA's public sample, not one for your key. Sign
with the [practice certificate and key](https://docs.fatoority.com/python/guides/invoice-signing/), which are that sample, and send
the invoice with the token and secret you got. In simulation and production, the
certificate belongs to your own key.

The [first sandbox invoice](https://docs.fatoority.com/python/guides/sandbox-walkthrough/) walks through this step by step.

## Report an invoice

Set `ZATCA_TOKEN` and `ZATCA_SECRET` to the final credentials. This sends a real
request to the sandbox.

Save this file, or [download it](https://docs.fatoority.com/assets/examples/python/api.py):

```python title="api.py"
import os
from fatoora import (
    Config, Environment, ProductionCsid, SignedInvoice, ZatcaClient,
)

# Use credentials issued for this same environment.
environment = Environment.NON_PRODUCTION
token = os.environ["ZATCA_TOKEN"]
secret = os.environ["ZATCA_SECRET"]
with ZatcaClient(Config(environment)) as client:
    with ProductionCsid(
        environment, token=token, secret=secret
    ) as credentials:
        with SignedInvoice.from_file("signed.xml") as invoice:
            with client.report_simplified_invoice(
                invoice, credentials, accept_language="en"
            ) as response:
                response.ensure_accepted()
                print("Invoice reporting accepted:", response.outcome.name)

```

Run it:

```sh
python api.py
```

You should see:

```text
Invoice reporting accepted: ACCEPTED
```

In `asyncio` code, use `AsyncZatcaClient`; see
[the asynchronous client](https://docs.fatoority.com/python/reference/package/#asynchronous-client).

## Read the result

A `200` status is not enough: ZATCA can send it and still reject the invoice.

```mermaid
%%{init: {"flowchart": {"nodeSpacing": 16, "rankSpacing": 28, "padding": 10}}}%%
flowchart TD
  sent["ZATCA responded,<br>or not"] --> good("Accepted or<br>duplicate?")
  good -->|Yes| store["Store the<br>response"]
  good -->|No| refused("Rejected?")
  refused -->|Yes| new["Fix the data,<br>issue a new<br>invoice"]
  refused -->|No| open("No clear response,<br>HTTP 429 or 5xx?")
  open -->|Yes| again["Send the<br>same signed<br>XML again"]
  open -->|No| fix["Fix the cause,<br>such as the<br>credentials"]
  classDef good stroke:#1f8a64,stroke-width:2px
  classDef bad stroke:#e0443a,stroke-width:2px
  classDef wait stroke:#b07a1a,stroke-width:2px
  class store good
  class new bad
  class again,fix wait
```

| Result | What to do |
| --- | --- |
| **Accepted** | Store the response with the invoice. Look at any warnings. |
| **Duplicate** | ZATCA already has it. Treat it as sent. |
| **Rejected** | Read the messages, fix the data, and issue a **new** invoice. |
| **No response** after a timeout, or a server error | ZATCA may have the invoice. Send **the same signed XML** again later. |

**Unusual responses**

| Result | What to do |
| --- | --- |
| **Unknown** because the response has no status that you know | This is no rejection. Send **the same signed XML** again. If the response is the same, look into it. |
| HTTP 400 that does not clearly say that the invoice was rejected | Do **not** issue a new invoice. Keep the response and read its message. If it does not say what is wrong, ask ZATCA. |

The `ensure_accepted` call in the example passes for an accepted invoice and for a duplicate. It
promises nothing else: a duplicate can have any status, and an accepted one can come without the cleared invoice.

The library sends each request once. `should_resend_to_confirm` on the response and on the error tells you when to send
the same XML again: see [Send again safely](https://docs.fatoority.com/python/reference/send-again/).

**Never build or sign an invoice twice**

ZATCA recognizes a repeat by its UUID and hash. An invoice that you build again, with a new
UUID or time, is a different invoice, so the sale could be reported twice. If you only sign it
again, the hash stays the same, but the signature and the QR code change: your copy is then
not the document that ZATCA has. Store the signed XML and send that.

## Clear a standard invoice

The steps are the same, with one difference: ZATCA stamps the invoice and sends it
back. **Give the buyer that version.**

```python
def clear(client: ZatcaClient, invoice: SignedInvoice, credentials: ProductionCsid) -> str | None:
    """Return the cleared XML, which is the invoice to give the buyer.

    ``None`` means that ZATCA accepted the invoice, but did not return it. Look for the
    cleared invoice in an earlier response. Do not give the buyer the XML you sent.
    Any other problem raises an error.
    """
    response = client.clear_standard_invoice(invoice, credentials)
    cleared = response.match_cleared_invoice(invoice)
    return cleared.xml if cleared else None
```

The example also checks that ZATCA returned the invoice you sent, and not another one. It returns no
invoice if ZATCA accepted yours without sending it back.
[The cleared invoice](https://docs.fatoority.com/python/reference/cleared-invoices/) explains what is checked, what is
not, and what each error means.

Store the cleared invoice as soon as you get it. If you send the same invoice again, you get a duplicate. That response
normally has the cleared invoice too, but do not count on it: use the one you stored.
**When ZATCA has cleared an invoice, never give the buyer the XML you sent:** it does not have ZATCA's stamp.

### If ZATCA has disabled clearance

**New in 0.9** ZATCA can disable clearance for a time. It then responds to a clearance request with HTTP 303 and a message, and
standard invoices are reported instead.

The library tells you, and you decide whether to report the same signed invoice:

```python
def clear_or_report(client: ZatcaClient, invoice: SignedInvoice, credentials: ProductionCsid) -> ValidationResponse:
    """Clear a standard invoice, or report the same one if ZATCA says that clearance is disabled."""
    try:
        response = client.clear_standard_invoice(invoice, credentials)
    except ClearanceDisabledError:
        response = client.report_standard_invoice(invoice, credentials)
    response.ensure_accepted()
    return response
```

When you report an invoice, no invoice comes back, only a status. ZATCA's documents do not say what to give the buyer
then, so ask ZATCA.
[When clearance is disabled](https://docs.fatoority.com/python/reference/clearance-disabled/) explains when to use this, and what nobody could test in simulation or production yet.

## Next

- [Go live](https://docs.fatoority.com/python/guides/go-live/)
- [Renew your credentials](https://docs.fatoority.com/python/guides/renewal/)
- [Fix common errors](https://docs.fatoority.com/python/guides/troubleshooting/)
- [API client reference](https://docs.fatoority.com/python/reference/api-client/), with timeouts, proxies and every call
