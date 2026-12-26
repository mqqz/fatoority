---
title: Binary security token evidence and open questions
description: How ZATCA encodes the certificate in a binarySecurityToken, where that comes from, and what is still uncertain.
---

# Binary security token evidence

`Certificate::from_binary_security_token` in `fatoora-core/src/certificate.rs` accepts one form of
`binarySecurityToken`: the DER certificate in Base64, encoded in Base64 again. Anything else is an
error. It does not try other forms.

## Confirmed

| Behavior | Source |
| --- | --- |
| The token of compliance credentials and the token of production credentials both hold the signing certificate, in Base64. The decoded text goes into the SDK's `cert.pem`. | ZATCA staff, for [both kinds](https://zatca1.discourse.group/t/which-cert-for-sign-invoice-i-use/3262); the answers in [this thread](https://zatca1.discourse.group/t/integration-with-zatca/3045) for `cert.pem` |
| `cert.pem` of the SDK is itself the DER certificate in Base64, without PEM lines. So the token has two layers. | The SDK's own file; see `THIRD_PARTY_NOTICES.md` |
| The sandbox uses this form for compliance, production and renewed credentials | Live tests in `fatoora-core/tests/api_live.rs`, run on 2026-12-26 |
| The sandbox issues the compliance certificate for the key of the CSR | The same live tests |
| The sandbox does not issue a production certificate. It returns a static one, which is the sample of the ZATCA SDK, whatever the key of the CSR is. | ZATCA staff, for [the static CSID](https://zatca1.discourse.group/t/simplified-signed-xml-validation-issue/7799); live test `post_production_csid_sandbox` for which certificate it is |
| The sandbox answers a renewal with another certificate, which does not match the key of the CSR either | Live test of 2026-12-26 |

## Not confirmed

- **Simulation and production.** We have no capture of our own. ZATCA staff describe one form and
  do not name an exception.
- **An official specification.** Neither the
  [Detailed Technical Guideline](https://zatca.gov.sa/en/E-Invoicing/Introduction/Guidelines/Documents/E-invoicing-Detailed-Technical-Guideline.pdf)
  nor the
  [Developer Portal manual](https://www.zatca.gov.sa/en/E-Invoicing/SystemsDevelopers/ComplianceEnablementToolbox/Documents/Developer%20Portal%20User%20Manual.pdf)
  describes the two layers.
- **Other forms.** We found no report of a token with a single layer, or with PEM lines inside. If
  ZATCA sends one, reading the certificate fails with `invalid_nested_base64`, and the credentials
  still work for requests.

The fixture `certs/zatca_cert_b64.txt` is the SDK's public sample certificate in the form of a token.
