# Renewal responses

`responses.json` has the answers to `PATCH production/csids`, with the token and secret replaced by `<redacted>`.

- `sandbox`: captured on 2026-12-26 from `https://gw-fatoora.zatca.gov.sa/e-invoicing/developer-portal`, with a disposable key and the public test OTP. `scope` in each case says what was changed to provoke a refusal. The live test `renew_csid_sandbox_skips_compliance_checks` checks that the renewal still has this shape.
- `reported`: not captured by us. The HTTP 428 is the shape of a simulation response in a public report, answered by ZATCA staff: <https://zatca1.discourse.group/t/how-to-renew-expired-pcsid/524>. The refusal with ID `-2` is the shape in reports about first credentials: <https://zatca1.discourse.group/t/5626>. Neither has the reporter's values. Replace them with our own captures once we have simulation credentials.

What is confirmed and what is not: `docs/development/renewal-evidence.md`.
