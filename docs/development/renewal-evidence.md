---
title: Certificate renewal evidence and open questions
description: What is confirmed about renewing ZATCA production credentials, where it comes from, what is still uncertain, and how the decoder handles it.
---

# Certificate renewal evidence

`PATCH production/csids` renews production credentials. The decoder in
`fatoora-core/src/api/prepared.rs` accepts two answers:

| Status | `dispositionMessage` | Result |
| --- | --- | --- |
| 428 | `NOT_COMPLIANT` | `ComplianceRequired`, with compliance credentials |
| 200 | `ISSUED` | `Renewed`, with production credentials |

Any other 2xx or 428 is an error without the credentials.

## Confirmed

| Behavior | Source |
| --- | --- |
| The answer is a 428 with a new CSID. It is used for the compliance checks, then exchanged through `POST production/csids`. | ZATCA staff, for [the 428](https://zatca1.discourse.group/t/clarification-needed-on-certificate-renewal-process/3178) and [the steps](https://zatca1.discourse.group/t/how-to-renew-expired-pcsid/524) |
| The old CSID is revoked when the final one is issued | [Detailed Technical Guideline](https://zatca.gov.sa/en/E-Invoicing/Introduction/Guidelines/Documents/E-invoicing-Detailed-Technical-Guideline.pdf), section 3.3.5 |
| The sandbox answers 200 with `ISSUED`, with the fields at the top level. Exchanging those credentials again gives 401, so they are final. | Our captures of 2026-12-26 |
| The sandbox answers 401 with an empty body for unknown credentials, and 400 for a missing or wrong OTP or a bad CSR | Our captures of 2026-12-26 |
| An OTP is taken once, also by a request that failed. A second request with it gets `Invalid-OTP`, the same code as for an expired or wrong one. | Answers in the Fatoora Developer Community about simulation, 2024: [renewal](https://zatca1.discourse.group/t/renew-csid-error/2115), [onboarding](https://zatca1.discourse.group/t/invalid-otps-in-simulation-env/3765). Both are from an account that the forum marks as staff. |

The captures are in `fatoora-core/tests/fixtures/renewal`, without credentials. The live test
`renew_csid_sandbox_skips_compliance_checks` compares the sandbox with them.

## Not confirmed

- **The exact 428 body.** We have no capture of our own. The fixture has the shape of a
  simulation answer in a public report.
- **Production.** ZATCA staff describe one process, but we have not seen an answer from the
  production environment.
- **The `value` wrapper.** The decoder reads fields in a `value` object, as it always has. No
  capture has one.
- **A 200 with `ISSUED` outside the sandbox.** It is accepted, because the status and the
  disposition agree.
- **How long the credentials of a 428 can be exchanged**, and whether a second renewal replaces
  them.
- **A renewal without an answer.** Sending it again with the same OTP is expected to be refused,
  so it tells nothing about the first request. That is why a request with an OTP that got no
  complete answer is `CredentialsResponseLost`, for which `is_transient` and
  `should_resend_to_confirm` are false (issue 177). Whether the old credentials still work
  depends on which answer was lost.
- **HTTP 429 or 5xx to a request with an OTP.** The staff answers speak of a request that failed, and
  not of a gateway that refused it before ZATCA read the OTP. The same OTP may still work then. The
  error does not count on it: `is_transient` and `should_resend_to_confirm` are false for every
  answer to such a request. Asking for a new OTP is one step in the portal, and trying the old one
  can give `Invalid-OTP`, which hides the first problem.
- **Invoices signed before a renewal.** We found no ZATCA statement on whether an invoice that
  was signed with the old certificate can be reported with the new credentials. The client does
  not compare the two.

A capture from simulation answers the first point. Remove the token and secret, and replace the
`reported` fixture with it.
