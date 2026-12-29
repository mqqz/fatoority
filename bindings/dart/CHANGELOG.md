## 0.9.0

This release has breaking changes: [what to change](https://docs.fatoority.com/dart/upgrading/0.9/).

- Invoices state their issue time in Riyadh time. In UTC, a sale between 00:00 and 03:00 has the date of the day before.
- `renewCsid` returns an outcome that says whether you got compliance or production credentials. In simulation and
  production, 0.8 returned compliance credentials as production credentials.
- `ZatcaClient.timeout` is never null: a request ends after 60 seconds unless you set another time.
- `validateForIssuance` checks whether a signed invoice is ready to send, and `ChainPosition` gives the counter and previous
  hash of the next invoice.
- `SignedInvoice.invoiceHash` replaces the deprecated `signedHash`.
- `LICENSE` has only the MIT and Apache 2.0 licenses. The other notices are in `NOTICES`.

All changes are in the [project changelog](https://github.com/mqqz/fatoority/blob/main/CHANGELOG.md).

## 0.8.0

First release for Dart and Flutter. Changes to the shared Rust core are in the
[project changelog](https://github.com/mqqz/fatoority/blob/main/CHANGELOG.md).
