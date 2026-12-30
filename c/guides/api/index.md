# Report and clear invoices

Source: https://docs.fatoority.com/c/guides/api/

A simplified (B2C) invoice is **reported** within 24 hours. A standard (B2B)
invoice is **cleared** before the buyer gets it. Both need credentials.

You need [a project with the package installed](https://docs.fatoority.com/c/#set-up-a-project) and
[a signed invoice](https://docs.fatoority.com/c/guides/invoice-signing/) saved as `signed.xml`. It must be signed
with the certificate that belongs to your credentials.

## Get credentials

You do this once per device.

1. [Create a CSR and private key](https://docs.fatoority.com/c/guides/csr/).
   To read the saved files again, use
   `fatoora_csr_from_pem` and `fatoora_signing_key_from_pem`.
2. Get a one-time password (OTP) from the Fatoora portal. In the sandbox, use the
   one in the [developer portal](https://sandbox.zatca.gov.sa/IntegrationSandbox).
3. Exchange both for temporary credentials. Sign your sample invoices with the
   certificate in them, send the samples, and ask for the final credentials:

```c
/* Signing uses up the samples, but you still free them. */
FatooraStatus onboard(const FatooraZatcaClient *client, const FatooraCsr *csr, const FatooraSigningKey *key,
                      const char *otp, FatooraFinalizedInvoice *const *samples, size_t count,
                      FatooraProductionCsid **out, FatooraError **error) {
    FatooraComplianceCsid *compliance = NULL;
    FatooraCertificate *certificate = NULL;
    FatooraInvoiceSigner *signer = NULL;
    FatooraStatus status = fatoora_zatca_client_request_compliance_csid(client, csr, otp, &compliance, error);
    if (status == FATOORA_OK) status = fatoora_compliance_csid_certificate(compliance, &certificate, error);
    if (status == FATOORA_OK) status = fatoora_invoice_signer_new(certificate, key, &signer, error);
    for (size_t i = 0; i < count && status == FATOORA_OK; i++) {
        FatooraSignedInvoice *invoice = NULL;
        FatooraValidationResponse *response = NULL;
        status = fatoora_invoice_signer_sign(signer, samples[i], &invoice, error);
        if (status == FATOORA_OK) status = fatoora_zatca_client_check_invoice_compliance(client, invoice, compliance, &response, error);
        if (status == FATOORA_OK) status = fatoora_validation_response_ensure_accepted(response, error);
        fatoora_validation_response_free(response);
        fatoora_signed_invoice_free(invoice);
    }
    if (status == FATOORA_OK) status = fatoora_zatca_client_request_production_csid(client, compliance, out, error);
    fatoora_invoice_signer_free(signer);
    fatoora_certificate_free(certificate);
    fatoora_compliance_csid_free(compliance);
    return status;
}
```

Send one sample of each document your CSR allows: invoice, credit note and debit
note, for simplified and for standard invoices. Keep the key and the final token and
secret in a secret store.

## Sign with your certificate

The token of your credentials holds your certificate, so you do not need to store it
separately. Real invoices need the certificate of the **final** credentials:

```c
/* Sets *out to a signer for real invoices, with the certificate in the final credentials. */
FatooraStatus create_signer(const FatooraProductionCsid *credentials, const FatooraSigningKey *key,
                            FatooraInvoiceSigner **out, FatooraError **error) {
    FatooraCertificate *certificate = NULL;
    char *expiry = NULL;
    FatooraStatus status = fatoora_production_csid_certificate(credentials, &certificate, error);
    if (status == FATOORA_OK) status = fatoora_certificate_not_after(certificate, &expiry, error);
    if (status == FATOORA_OK) printf("Renew before %s\n", expiry);
    if (status == FATOORA_OK) status = fatoora_invoice_signer_new(certificate, key, out, error);
    fatoora_string_free(expiry);
    fatoora_certificate_free(certificate);
    return status;
}
```

A key that does not belong to the certificate is an error. If the key is in an HSM or KMS,
[use the certificate to sign there](https://docs.fatoority.com/c/guides/external-signing/) instead of creating a signer.

**The sandbox gives everyone the same final certificate**

The final certificate in the sandbox is ZATCA's public sample, not one for your key. Sign
with the [practice certificate and key](https://docs.fatoority.com/c/guides/invoice-signing/), which are that sample, and send
the invoice with the token and secret you got. In simulation and production, the
certificate belongs to your own key.

The [first sandbox invoice](https://docs.fatoority.com/c/guides/sandbox-walkthrough/) walks through this step by step.

## Report an invoice

Set `ZATCA_TOKEN` and `ZATCA_SECRET` to the final credentials. This sends a real
request to the sandbox.

Save this file, or [download it](https://docs.fatoority.com/assets/examples/c/api.c):

```c title="api.c"
#include "fatoora.h"
#include <stdio.h>
#include <stdlib.h>

int main(int argc, char **argv) {
    if (argc != 2) {
        fprintf(argc == 1 ? stdout : stderr,
            "Usage: %s signed-invoice.xml\n"
            "Submits a simplified invoice to the non-production gateway.\n",
            argv[0]);
        return argc == 1 ? 0 : 1;
    }
    const char *token = getenv("ZATCA_TOKEN");
    const char *secret = getenv("ZATCA_SECRET");
    if (!token || !secret) {
        fputs("Set ZATCA_TOKEN and ZATCA_SECRET first.\n", stderr);
        return 1;
    }
    FatooraConfig *config = NULL;
    FatooraSignedInvoice *invoice = NULL;
    FatooraProductionCsid *credentials = NULL;
    FatooraZatcaClient *client = NULL;
    FatooraValidationResponse *response = NULL;
    FatooraError *error = NULL;
    FatooraStatus status = FATOORA_OK;
    int exit_code = 1;
#define TRY(call) \
    do { \
        status = (call); \
        if (status != FATOORA_OK) goto cleanup; \
    } while (0)
    TRY(fatoora_signed_invoice_from_file(argv[1], &invoice, &error));
    TRY(fatoora_config_new(FATOORA_NON_PRODUCTION, &config, &error));
    TRY(fatoora_zatca_client_new(config, &client, &error));
    TRY(fatoora_production_csid_new(FATOORA_NON_PRODUCTION, NULL,
        token, secret, &credentials, &error));
    TRY(fatoora_zatca_client_report_simplified_invoice(client, invoice,
        credentials, "en", &response, &error));
    /* Receiving a response does not establish acceptance. */
    TRY(fatoora_validation_response_ensure_accepted(response, &error));
    puts("Invoice reporting accepted.");
    exit_code = 0;
cleanup:
    if (exit_code) fprintf(stderr, "Error %d: %s\n%s\n", (int)status,
        fatoora_error_message(error), fatoora_error_details_json(error));
    fatoora_validation_response_free(response);
    fatoora_zatca_client_free(client);
    fatoora_production_csid_free(credentials);
    fatoora_signed_invoice_free(invoice);
    fatoora_config_free(config);
    fatoora_error_free(error);
    return exit_code;
}

```

Run it:

```sh
cc -std=c11 -Iinclude api.c src/fatoora.c -L. -lfatoora_ffi -Wl,-rpath,'$ORIGIN' -o api
./api signed.xml
```

You should see:

```text
Invoice reporting accepted.
```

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

The `fatoora_validation_response_ensure_accepted` call in the example passes for an accepted invoice and for a duplicate. It
promises nothing else: a duplicate can have any status, and an accepted one can come without the cleared invoice.

The library sends each request once. `fatoora_validation_response_should_resend_to_confirm` and `fatoora_error_should_resend_to_confirm` tell you when to send
the same XML again: see [Send again safely](https://docs.fatoority.com/c/reference/send-again/).

**Never build or sign an invoice twice**

ZATCA recognizes a repeat by its UUID and hash. An invoice that you build again, with a new
UUID or time, is a different invoice, so the sale could be reported twice. If you only sign it
again, the hash stays the same, but the signature and the QR code change: your copy is then
not the document that ZATCA has. Store the signed XML and send that.

## Clear a standard invoice

The steps are the same, with one difference: ZATCA stamps the invoice and sends it
back. **Give the buyer that version.**

```c
/* Sets *xml to the cleared XML, which is the invoice to give the buyer. NULL means that ZATCA
   accepted the invoice, but did not return it. Look for the cleared invoice in an earlier
   response. Do not give the buyer the XML you sent.
   Free *xml with fatoora_string_free. */
FatooraStatus clear_invoice(const FatooraZatcaClient *client, const FatooraSignedInvoice *invoice,
                            const FatooraProductionCsid *credentials, char **xml, FatooraError **error) {
    FatooraValidationResponse *response = NULL;
    FatooraStatus status = fatoora_zatca_client_clear_standard_invoice(
        client, invoice, credentials, "en", &response, error);
    FatooraClearedInvoice *cleared = NULL;
    *xml = NULL;
    if (status == FATOORA_OK)
        status = fatoora_validation_response_match_cleared_invoice(response, invoice, &cleared, error);
    if (status == FATOORA_OK && cleared) status = fatoora_cleared_invoice_xml(cleared, xml, error);
    fatoora_cleared_invoice_free(cleared);
    fatoora_validation_response_free(response);
    return status;
}
```

The example also checks that ZATCA returned the invoice you sent, and not another one. It returns no
invoice if ZATCA accepted yours without sending it back.
[The cleared invoice](https://docs.fatoority.com/c/reference/cleared-invoices/) explains what is checked, what is
not, and what each error means.

Store the cleared invoice as soon as you get it. If you send the same invoice again, you get a duplicate. That response
normally has the cleared invoice too, but do not count on it: use the one you stored.
**When ZATCA has cleared an invoice, never give the buyer the XML you sent:** it does not have ZATCA's stamp.

### If ZATCA has disabled clearance

**New in 0.9** ZATCA can disable clearance for a time. It then responds to a clearance request with HTTP 303 and a message, and
standard invoices are reported instead.

The library tells you, and you decide whether to report the same signed invoice:

```c
/* Clears a standard invoice, or reports the same one if ZATCA says that clearance is disabled.
   Check the outcome of *out, and free it with fatoora_validation_response_free. */
FatooraStatus clear_or_report(const FatooraZatcaClient *client, const FatooraSignedInvoice *invoice,
                              const FatooraProductionCsid *credentials, FatooraValidationResponse **out,
                              FatooraError **error) {
    FatooraError *refused = NULL;
    FatooraStatus status = fatoora_zatca_client_clear_standard_invoice(
        client, invoice, credentials, "en", out, &refused);
    if (fatoora_error_is_clearance_disabled(refused)) {
        fatoora_error_free(refused);
        return fatoora_zatca_client_report_standard_invoice(client, invoice, credentials, "en", out, error);
    }
    if (error) *error = refused;
    else fatoora_error_free(refused);
    return status;
}
```

When you report an invoice, no invoice comes back, only a status. ZATCA's documents do not say what to give the buyer
then, so ask ZATCA.
[When clearance is disabled](https://docs.fatoority.com/c/reference/clearance-disabled/) explains when to use this, and what nobody could test in simulation or production yet.

## Next

- [Go live](https://docs.fatoority.com/c/guides/go-live/)
- [Renew your credentials](https://docs.fatoority.com/c/guides/renewal/)
- [Fix common errors](https://docs.fatoority.com/c/guides/troubleshooting/)
- [API client reference](https://docs.fatoority.com/c/reference/api-client/), with timeouts, proxies and every call
