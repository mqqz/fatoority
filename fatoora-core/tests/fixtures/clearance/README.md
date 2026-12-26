# Clearance responses

`submitted.xml` is a made-up standard invoice, signed with the public sample certificate of the ZATCA SDK. The other files are the exact bodies of two answers to it. The number in the name is the HTTP status.

- `sandbox-202.json`: captured on 2026-12-26 from `https://gw-fatoora.zatca.gov.sa/e-invoicing/developer-portal`, with nothing removed or changed. The live test `clear_invoice_with_live_pcsid` checks that the sandbox still answers like this.
- `synthetic-200.json`: **not from ZATCA.** It is the cleared invoice of the sandbox, signed again by a test with a P-256 key whose certificate (`synthetic-certificate.txt`) is in the XML. The simulation environment signs in this way. The key is 32 bytes of the value 7. After a change, run `UPDATE_CLEARANCE_FIXTURE=1 cargo test -p fatoora-core --lib the_synthetic_fixture`.

What is confirmed and what is not: `docs/development/cleared-invoice-evidence.md`.
