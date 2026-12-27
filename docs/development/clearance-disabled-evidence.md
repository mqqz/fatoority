---
title: Disabled clearance evidence and open questions
description: What ZATCA documents about reporting standard invoices while clearance is disabled, how the library recognises it, and what nobody could confirm yet.
---

# Disabled clearance evidence

While ZATCA has disabled clearance, standard documents are reported instead of cleared.
`ZatcaClient::clear_standard_invoice` then fails with `ZatcaError::ClearanceDisabled`, and the caller can
pass the same signed invoice to `ZatcaClient::report_standard_invoice`. The code is in
`fatoora-core/src/api.rs` and `fatoora-core/src/api/response.rs`.

## What counts as proof

An answer says that clearance is disabled only if all of these are true:

- it answers a clearance request
- the HTTP status is 303
- the body is a JSON object, and its `message` is the text of ZATCA's API specification

The specification has a spelling mistake: "Clearance is deactiviated. Please use the
/invoices/reporting/single endpoint instead." The library also accepts "deactivated", in case ZATCA
corrects it. Every other 303 is an ordinary `ZatcaError::Response`, because a proxy or a login page can redirect
too. So is this message with another status, or in the answer to another request.

The error only means something if the clearance was sent with `Clearance-Status: 1`, as `clear_standard_invoice` always does
outside the sandbox. The sandbox [gives the same answer](#captured-from-the-sandbox) to `Clearance-Status: 0`, although
clearance works there. That is the only known way to try the workflow, so `ZatcaClientBuilder::disable_sandbox_clearance` sends
it. A client for simulation or production cannot be built with that setting, and neither can one whose endpoint is on
ZATCA's server but is not the sandbox. The library cannot see where a server of your own forwards the requests. `decode_response` does not know which header was sent.

If the body of the 303 breaks off, the error is `ResponseRead`, and the caller asks for clearance again.

## Confirmed

These are ZATCA's documents and answers of its staff, read on 2026-12-26:

- **Guideline**: the [Detailed Technical Guideline](https://zatca.gov.sa/en/E-Invoicing/Introduction/Guidelines/Documents/E-invoicing-Detailed-Technical-Guideline.pdf) of November 2022
- **Manual**: the [Developer Portal Manual, version 3](https://zatca.gov.sa/en/E-Invoicing/Introduction/Guidelines/Documents/DEVELOPER-PORTAL-MANUAL.pdf), of November 2022
- **Specification**: the Swagger file, release 2.1.0, behind the pages of the
  [Clearance API](https://sandbox.zatca.gov.sa/IntegrationSandbox/clearance-api) and the
  [Reporting API](https://sandbox.zatca.gov.sa/IntegrationSandbox/reporting-api). It describes the sandbox.

| Behavior | Source |
| --- | --- |
| The Clearance API answers 303 with a message that clearance is disabled and that the invoice must go to the Reporting API | Guideline, pages 70 and 78. Manual, page 64. |
| The body of the 303 is `{"message": "..."}` with the text above. `message` is the only field in the description. | Specification, Clearance API |
| It applies to standard invoices, credit notes and debit notes | Guideline, page 78. Manual, page 64. |
| The Reporting API accepts standard documents then, and still checks them as standard documents | Guideline, pages 51 and 70 |
| ZATCA adds no stamp and returns no QR code. The document is reported, not cleared. | Guideline, pages 51 and 70 |
| Both APIs take the same body and the same headers. `Clearance-Status` is "0" when clearance is disabled and "1" when it is enabled. | Specification, both APIs |
| The seller may include its own stamp and QR code when it asks for clearance. The invoices of the library always have both. | Guideline, page 51 |
| "303 - Clearance switched off - Please submit via reporting" | [Detailed Guideline](https://zatca.gov.sa/en/E-Invoicing/Introduction/Guidelines/Documents/E-Invoicing_Detailed__Guideline.pdf), page 53 |
| "clearance hasn't been disabled for a sigle time till now by ZATCA, it's just a pre-defined procedure" | [ZATCA staff, August 2025](https://zatca1.discourse.group/t/clearance-flag-enable-and-disable/7905) |
| A 409 from the Reporting API "implies that the B2C invoice" with this hash was already reported | [ZATCA's announcement](https://zatca1.discourse.group/t/deployment-notification-duplication-check-response-codes-208-and-409/7954) |

`fatoora-core/tests/fixtures/clearance/specification-303.json` is the example of the specification. It is not a
captured answer.

## Captured from the sandbox

The live test `report_invoice_while_clearance_is_disabled` sent the sample invoice of the repository to the developer
sandbox on 2026-12-26. The answers are `sandbox-303.json` and `sandbox-reported-202.json`, beside the example above.

- **A clearance with `Clearance-Status: 0` gets the 303**, with exactly the text of the specification and its spelling
  mistake. `Accept-Language: ar` gives the same English text.
- **The same signed invoice is then accepted by the Reporting API**: HTTP 202 and `"reportingStatus": "REPORTED"`, with
  warnings that belong to standard invoices, and no cleared invoice or QR code.
- **The same report a second time gets the same answer**, not a 208 or 409. The sandbox does not seem to look for duplicates,
  so this says nothing about production.

The caller's header caused this 303. It shows what the answer looks like, not that ZATCA has disabled clearance.

## What follows for the library

- **The same document goes in both requests.** The bodies are the same, and the message asks for "the document" to be
  sent to the other API. Nothing asks for a new UUID, counter or hash.
- **The call decides the `Clearance-Status`**, so no call has a setting for it:

  | Call | Sends | Why |
  | --- | --- | --- |
  | `clear_standard_invoice` | `1` | The specification: "1" when clearance is enabled. With `0` the sandbox answers 303. |
  | `report_standard_invoice` | `0` | The specification: "0" when clearance is disabled, the only time for this call. The sandbox accepted it. |
  | `report_simplified_invoice` | `0` | Not settled by the documents. Read literally, the specification gives `1` while clearance is enabled, but it does not say what the header means for an invoice that is never cleared. We keep `0`: the examples and live tests of the library always sent it, and the sandbox accepted it. |

  Requests that developers posted have the same values: [`0` for a report](https://zatca1.discourse.group/t/3648) and
  [`1` for a clearance](https://zatca1.discourse.group/t/3381). Another developer in the first thread reports with `1`, and
  ZATCA staff [say that neither API needs the header](https://zatca1.discourse.group/t/clearance-flag-enable-and-disable/7905),
  so a report with `1` may work as well.
- **HTTP 409 is an error**, not `InvoiceOutcome::Duplicate`, because ZATCA describes it only for simplified (B2C)
  invoices. This is why there is an `InvoiceOperation::StandardReporting`.
- **The client never sends the second request.** A 303 from the Reporting API is an ordinary error, so nothing can
  go back and forth.

## Reported by developers

- [The same message in a 303](https://zatca1.discourse.group/t/report-standard-invoice/2784), from the sandbox with
  `Clearance-Status: 0`. With `Clearance-Status: 1`, the same developer got a cleared invoice (September 2024). One developer
  writes the message with the mistake and another one without it.
- [The same message in a 400](https://zatca1.discourse.group/t/400-status-code-with-message-clearance-service-down/1819),
  in `validationResults`, in June 2024. ZATCA did not answer. We do not know whether clearance was disabled, so the
  library treats it as any other 400.
- While clearance is enabled, the Reporting API
  [refuses a standard invoice](https://zatca1.discourse.group/t/report-standard-invoice/2784) with a 400 and "XML Submitted
  using reporting API is not a simplified document", and does not report it (September 2024). So after this answer to a
  report, clearance is probably on again, and our guide says to ask for clearance.
  The sandbox [accepted our report](#captured-from-the-sandbox) with `Clearance-Status: 0`, although it also clears invoices.

## Not confirmed

These prevent us from saying that the workflow is ready for production:

- **The answer of simulation and production.** Nobody can provoke it there, and ZATCA had not disabled clearance by
  August 2025. If the message is different, callers get the ordinary error with ZATCA's text.
- **The answer to a reported standard invoice outside the sandbox.** The library expects the `reportingStatus` that the
  sandbox gives.
- **What a repeated standard invoice gets outside the sandbox.** In November 2022 the Guideline (page 78) said: "system will not
  reject a document for the reason that it is already submitted earlier", and "ZATCA will consider the Invoice only once based on
  unique identifiers such as UUID and hash of the invoice". The Detailed Guideline of May 2023 (page 60) does not allow
  a second submission, but says that it is not rejected "at the time of submission". The check with HTTP 208 and 409,
  announced in August 2025, is newer and does reject a repeated report. The announcement only describes the 409 for
  simplified invoices.
- **Whether simulation and production have the message in Arabic.** The specification and the sandbox only have the
  English one. An Arabic one would give the ordinary error.
- **What `Clearance-Status` does outside the sandbox.** ZATCA staff say to
  [ignore the header](https://zatca1.discourse.group/t/clearance-flag-enable-and-disable/7905). The library sends it
  because the specification requires it.
- **How soon to report, and which version the buyer gets.** The documents do not say.
- **Whether to clear the invoices later**, when clearance is back. The documents do not mention it.

The Manual also has a list of codes (pages 85 and 86) which says that both APIs answer 303 for a standard invoice
"while clearance is activated". For the Clearance API this contradicts the other pages and the specification. For
the Reporting API it would be the opposite case, which the library treats as any other error.
