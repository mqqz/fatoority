---
title: Cleared invoice evidence and open questions
description: What ZATCA changes when it clears an invoice, where that is confirmed, what the matching checks accept because of it, and what is still uncertain.
---

# Cleared invoice evidence

`ValidationResponse::match_cleared_invoice` compares the invoice in a clearance response with the
submitted one, and `ClearedInvoice::verify_signature` checks its new signature. The code is in
`fatoora-core/src/api/cleared.rs` and `fatoora-core/src/invoice/validation/integrity/cleared.rs`.

## What each step establishes

| Step | Establishes | Does not establish |
| --- | --- | --- |
| Matching | The invoice has the content that was submitted: the invoice hash is the same. It has a signature that the key of the submitted invoice did not make, and a QR code with the invoice's values, that hash and that signature. | That the new signature is good |
| `verify_signature` | The signature, the hashes, the certificate and the QR code belong together | Whose certificate it is |
| Neither | | That the certificate is ZATCA's, valid or not revoked. That the response came from ZATCA. |

The hash leaves out `UBLExtensions`, the `QR` reference and `cac:Signature`. Matching says nothing about
other text in those three parts.

Signing the same invoice twice can give two different signatures, so another signature value does not
prove a new signer. Matching therefore tests each signature with the submitted invoice's key, and does
not count the ones that pass. It does not compare certificates: the sandbox returns the public sample
certificate, which is also the one that signed our captured invoice.

## Confirmed

"Simulation example" is a cleared invoice in a
[public report](https://zatca1.discourse.group/t/invoice-with-not-subject-to-vat-item-received-202-response/7209).
We ran the checks on it and they pass. It has a real company's data, so it is not in this repository.

| Behavior | Source |
| --- | --- |
| Clearance adds ZATCA's stamp, and adds or updates the QR code | [Detailed Technical Guideline](https://zatca.gov.sa/en/E-Invoicing/Introduction/Guidelines/Documents/E-invoicing-Detailed-Technical-Guideline.pdf), section 4.3.2 |
| Clearance does not change the hash | The same guideline, questions and answers. Our sandbox capture agrees. |
| The new signature replaces the submitted one: there is one signature, not two | Our sandbox capture. The guideline says that ZATCA "will add an additional Stamp", so matching allows both. |
| The signature has the same form as ours: ECDSA with SHA-256 over the bytes of the invoice hash | Sandbox capture (structure and hashes), simulation example (everything) |
| The simulation signs with a P-256 key, in a self-signed certificate named `zatca-einvoicing-sim` | Simulation example |
| The sandbox returns the public sample certificate of the SDK, but its signature is not from that key. `verify_signature` therefore always fails there. | Sandbox captures |
| The QR code has tags 1 to 8. Tag 7 is the new signature and tag 8 the key of the new certificate. | Sandbox capture, simulation example |
| A UTC issue time (`12:30:00Z`) is Riyadh time without an offset in the QR code (`15:30:00`) | Sandbox capture, and [ZATCA staff](https://zatca1.discourse.group/t/reporting-simplified-invoices-using-zatca-sdk/1048) |
| A 208 or a 409 is the answer for an invoice that ZATCA accepted before: "if an invoice has previously been Accepted or Accepted with warnings". A 409 needs "no additional action", and a 208 comes "WITH a signed copy of the cleared invoice". This is why a duplicate counts as accepted. | [ZATCA's announcement of December 2024](https://zatca1.discourse.group/t/4611), by a staff account, before the change was released |
| A 208 for a repeated invoice includes the cleared invoice, with ZATCA's signature and QR code | The same announcement, and [the announcement of August 2025](https://zatca1.discourse.group/t/deployment-notification-duplication-check-response-codes-208-and-409/7954) that it is in production |
| ZATCA keeps the hash of an invoice for 24 hours to find duplicates. "Repeated instances of sending duplicate invoices will be flagged for investigation." | The announcement of August 2025. The one of December 2024 says that ZATCA watches how many 208 answers a taxpayer gets, and that a 208 does not replace storing the first answer. |

The captures of 2026-12-26 are in `fatoora-core/tests/fixtures/clearance`, next to a synthetic answer
that `verify_signature` accepts.

## Reported by developers

These are not confirmed by ZATCA, but rejecting such an invoice would reject what ZATCA cleared. The
hash already proves the content, so the check of the QR code accepts them:

- **Tag 4 without rounding or prepayment.** [Production has written](https://zatca1.discourse.group/t/wrong-invoice-amount-on-zatca-qr/4623)
  the total with VAT (`TaxInclusiveAmount`) instead of the amount to pay. Either one passes.
- **Tag 5 in riyals.** The QR code of an invoice in another currency
  [has the VAT in SAR](https://zatca1.discourse.group/t/qr-for-foreign-currency-invoice-showing-incorrect-currency/7520).
  Any VAT total of the invoice passes.
- **CLEARED without an invoice.** It has happened [with a 200](https://zatca1.discourse.group/t/the-simulation-portal-return-null-cleared-invoice/427).
  Matching gives `None` then and no error: ZATCA accepted the invoice.

## Not confirmed

- **A cleared invoice from production.** We have not seen one. If its signature has another form,
  matching still works and `verify_signature` says `UnsupportedSignature`.
- **ZATCA's production certificate**, and how to check it. The guidelines, ZATCA's standards and the
  developer community gave us no certificate or chain for the stamp on cleared invoices, so the SDK cannot
  say that a certificate is ZATCA's.
- **Two signatures.** Matching accepts them. `verify_signature` says `UnsupportedSignature`.
- **Sending an invoice again after 24 hours.** The announcements do not say what happens then.
- **The body of a 208.** We rely on the announcements, and have no capture of our own.
- **A 208 for an invoice that was rejected before.** For the 409, both announcements say that the invoice
  was accepted the first time. For the 208, only the one of December 2024 says so: the one of August 2025
  speaks of the same hash within 24 hours.
- **How ZATCA writes a local issue time in the QR code.** The simulation example has the same time in
  both places. The SDK itself writes UTC times.
