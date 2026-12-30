---
title: Issuance validation evidence and guarantees
description: What fatoority guarantees at each step up to a locally validated invoice, where the certificate checks come from, and what is still uncertain.
---

# Issuance validation evidence

`Validator::validate_for_issuance` in `fatoora-core/src/invoice/validation/issuance.rs` is the strict
check of a signed invoice before it is issued. It returns a `LocallyValidatedInvoice` or an error.

## What each step guarantees

| You have | It guarantees | It does not |
| --- | --- | --- |
| `InvoiceBuilder` | Nothing until `build` | |
| `FinalizedInvoice` | The required fields are there and in range, and the totals add up | Schema, business rules, chain |
| `SignedInvoice` | Also: the stored invoice hash is the digest of its XML, the signature verifies with the certificate in the XML, the signed properties match that certificate, and the QR code matches the invoice. It cannot be changed afterwards. | Schema, business rules, chain, what the certificate says about its owner |
| A valid `ZatcaValidationReport` | Every stage of the SDK profile that applies completed without an error. This is about the XML text you passed. For a standard invoice, the profile skips the signature and the QR code. | The counter, the certificate's VAT number, invoice types and validity |
| `LocallyValidatedInvoice` | All of the above for one signed invoice, its chain position, and the certificate checks below | Anything that only ZATCA knows |

`SignedInvoice` has only two sources, signing and parsing signed XML, and both run the same
verification (`integrity::verify_signed`). So the strict check does not hash or verify a standard
invoice again. For a simplified one, the profile has its own signature and QR stages, which are
stricter about the text of amounts, and they run as usual.

A `LocallyValidatedInvoice` is created in one place and has no other constructor and no
deserialization. A stored report cannot become one: read the signed XML and check it again.

## Checks outside the SDK profile

The profile `zatca-sdk-238-R3.4.8` and its report are unchanged. The findings of the additional checks
are apart from it, and have their own layers. So the profile report can be valid for an invoice that
the strict check rejects. The verdict is the outcome of the `IssuanceReport`, which has the profile
report and these findings, and is the same on the result and on the error:

| Layer | Code | Severity |
| --- | --- | --- |
| `invoice_counter` | `ICV_MISMATCH` | Error |
| `certificate` | `CERTIFICATE_VAT_MISMATCH` | Error |
| `certificate` | `CERTIFICATE_VAT_UNKNOWN` | Warning |
| `certificate` | `CERTIFICATE_INVOICE_TYPE_MISMATCH` | Error |
| `certificate` | `CERTIFICATE_INVOICE_TYPES_UNKNOWN` | Warning |
| `certificate` | `CERTIFICATE_NOT_YET_VALID`, `CERTIFICATE_EXPIRED` | Error |

`UNKNOWN` means that the certificate does not state the value, or not in the form that ZATCA uses.
That proves nothing about the invoice, so it is a warning. The profile's own `PIH_MISMATCH` covers
the previous invoice hash of the chain position.

## Confirmed

| Rule | Source |
| --- | --- |
| A CSID must not have expired, and must have been obtained for the right functionality map: `1000` standard, `0100` simplified, `1100` both | [Detailed Technical Guideline](https://zatca.gov.sa/en/E-Invoicing/Introduction/Guidelines/Documents/E-invoicing-Detailed-Technical-Guideline.pdf), section 4.1 |
| The VAT number of the seller must be the one in the certificate. Otherwise ZATCA answers with the error `certificate-permissions`. | ZATCA staff, for [clearance](https://zatca1.discourse.group/t/2505/2) and for [third-party invoices](https://zatca1.discourse.group/t/690/2) |
| For a self-billed invoice, it is the VAT number of the buyer | [ZATCA staff](https://zatca1.discourse.group/t/self-billing-errors/4491/2). The answer from ZATCA in the same thread has the error `SELF_BILLED_VALIDATION`, "Buyer vat number in the provided certificate is not equal the vat number in the XML". |
| Devices of a VAT group get a certificate for the VAT number of the group, not of the member | The Detailed Technical Guideline, section 4.2. A certificate with the member's number is revoked. |
| The buyer submits a self-billed invoice | The Detailed Technical Guideline, sections 4.1 and 4.3.2 |

## Not confirmed

- **The seller's VAT number of a third-party invoice.** In the thread cited above, ZATCA staff say that
  it must be the one in the certificate. A user [answered later](https://zatca1.discourse.group/t/690/5)
  that the simulation portal gave them an error exactly when the two were the same. Nobody replied to
  that. We follow the staff's answer, so another VAT number is an error.
- **Which certificate ZATCA compares.** The error speaks of the *authentication* certificate, which is
  the one in the credentials of the request. We check the *signing* certificate, because it is in the
  invoice. They are the same if you sign with the certificate of your credentials.
- **An invoice signed before the certificate expired and sent afterwards.** The guideline only says
  that a device can submit while the CSID has not expired. We compare with the evaluation time that
  you give.
- **A standard invoice signed with an unsuitable certificate.** ZATCA adds its own signature during
  clearance, and we have not tested whether it looks at yours. We check both types of invoice.
