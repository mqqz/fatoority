# Report and clear invoices

Source: https://docs.fatoority.com/cli/guides/api/

A simplified (B2C) invoice is **reported** within 24 hours. A standard (B2B)
invoice is **cleared** before the buyer gets it. Both need credentials.

You need [the command line installed](https://docs.fatoority.com/cli/#set-up-a-project) and
[a signed invoice](https://docs.fatoority.com/cli/guides/invoice-signing/) saved as `signed.xml`. It must be signed
with the certificate that belongs to your credentials.

## Get credentials

You do this once per device.

1. [Create a CSR and private key](https://docs.fatoority.com/cli/guides/csr/).
2. Get a one-time password (OTP) from the Fatoora portal. In the sandbox, use the
   one in the [developer portal](https://sandbox.zatca.gov.sa/IntegrationSandbox).
3. Exchange both for temporary credentials. Sign your sample invoices with the
   certificate in them, send the samples, and ask for the final credentials:

These commands need `curl` 7.82 or later and `jq`.

```sh
API=https://gw-fatoora.zatca.gov.sa/e-invoicing/developer-portal

# 1. Temporary credentials
curl -s $API/compliance -H 'Accept-Version: V2' -H "OTP: $ZATCA_OTP" \
  --json "{\"csr\": \"$(base64 < csr.pem | tr -d '\n')\"}" > compliance.json

# 2. Sign each sample invoice with the temporary certificate, and send it
fatoora cert-info --credentials compliance.json --format pem > compliance.pem
fatoora sign --invoice sample.xml --cert compliance.pem --key key.pem --signed-invoice sample-signed.xml
fatoora invoice-request --invoice sample-signed.xml --api-request request.json
curl -s $API/compliance/invoices -H 'Accept-Version: V2' \
  -u "$(jq -r '.binarySecurityToken + ":" + .secret' compliance.json)" --json @request.json

# 3. Final credentials
curl -s $API/production/csids -H 'Accept-Version: V2' \
  -u "$(jq -r '.binarySecurityToken + ":" + .secret' compliance.json)" \
  --json "$(jq '{compliance_request_id: .requestID}' compliance.json)" > credentials.json
```

Send one sample of each document your CSR allows: invoice, credit note and debit
note, for simplified and for standard invoices. Keep the key and the final token and
secret in a secret store.

## Sign with your certificate

The token of your credentials holds your certificate, so you do not need to store it
separately. Real invoices need the certificate of the **final** credentials:

```sh
fatoora cert-info --credentials credentials.json --format pem > certificate.pem
fatoora cert-info --cert certificate.pem # its expiry, VAT number and invoice types
fatoora sign --invoice invoice.xml --cert certificate.pem --key key.pem --signed-invoice signed.xml
```

A key that does not belong to the certificate is an error. If the key is in an HSM or KMS,
[use the certificate to sign there](https://docs.fatoority.com/cli/guides/external-signing/) instead of creating a signer.

**The sandbox gives everyone the same final certificate**

The final certificate in the sandbox is ZATCA's public sample, not one for your key. Sign
with the [practice certificate and key](https://docs.fatoority.com/cli/guides/invoice-signing/), which are that sample, and send
the invoice with the token and secret you got. In simulation and production, the
certificate belongs to your own key.

## Report an invoice

Set `ZATCA_TOKEN` and `ZATCA_SECRET` to the final credentials. This sends a real
request to the sandbox.

The CLI prepares the request. Send it with `curl`:

```sh
fatoora invoice-request --invoice signed.xml --api-request request.json

curl -s https://gw-fatoora.zatca.gov.sa/e-invoicing/developer-portal/invoices/reporting/single \
  -u "$ZATCA_TOKEN:$ZATCA_SECRET" \
  -H 'Accept-Version: V2' -H 'Accept-Language: en' -H 'Clearance-Status: 0' \
  --json @request.json
```

The invoice is accepted when the response has `"reportingStatus": "REPORTED"`. With HTTP 409, ZATCA already
has it, whatever the body says. To see the status, add `-w '\n%{http_code}\n'`.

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

**Never build or sign an invoice twice**

ZATCA recognizes a repeat by its UUID and hash. An invoice that you build again, with a new
UUID or time, is a different invoice, so the sale could be reported twice. If you only sign it
again, the hash stays the same, but the signature and the QR code change: your copy is then
not the document that ZATCA has. Store the signed XML and send that.

## Clear a standard invoice

The steps are the same, with one difference: ZATCA stamps the invoice and sends it
back. **Give the buyer that version.**

Send the same `request.json` to `/invoices/clearance/single` with
`Clearance-Status: 1`. When the response has `"clearanceStatus": "CLEARED"`, decode the
invoice:

```sh
jq -r .clearedInvoice response.json | base64 -d > cleared.xml
```

Store the cleared invoice as soon as you get it. If you send the same invoice again, you get a duplicate. That response
normally has the cleared invoice too, but do not count on it: use the one you stored.
**When ZATCA has cleared an invoice, never give the buyer the XML you sent:** it does not have ZATCA's stamp.

### If ZATCA has disabled clearance

ZATCA can disable clearance for a time. It then responds to a clearance request with HTTP 303 and a message, and
standard invoices are reported instead.

Read the message, because a proxy can send 303 too. ZATCA documents this one, with the spelling mistake:

```json
{ "message": "Clearance is deactiviated. Please use the /invoices/reporting/single endpoint instead." }
```

Only then send the **same** `request.json` to `/invoices/reporting/single` with `Clearance-Status: 0`. Do not
follow the redirect with `curl -L`. The invoice is reported when the response has `"reportingStatus": "REPORTED"`.
No invoice comes back then, and ZATCA's documents do not say what to give the buyer. Ask ZATCA.

If the report gets no response, send the same request to the same endpoint again. HTTP 409 can mean that the invoice was
already reported: read the message, and do not make a new invoice.

## Next

- [Go live](https://docs.fatoority.com/cli/guides/go-live/)
- [Renew your credentials](https://docs.fatoority.com/cli/guides/renewal/)
- [Fix common errors](https://docs.fatoority.com/cli/guides/troubleshooting/)
