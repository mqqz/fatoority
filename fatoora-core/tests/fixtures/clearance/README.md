# Clearance responses

`submitted.xml` is a made-up standard invoice, signed with the public sample certificate of the ZATCA SDK. The JSON files are bodies of answers from the clearance API, and one from the reporting API. The number in the name is the HTTP status.

- `sandbox-202.json`: captured on 2026-12-26 from `https://gw-fatoora.zatca.gov.sa/e-invoicing/developer-portal`, with nothing removed or changed. The live test `clear_invoice_with_live_pcsid` checks that the sandbox still answers like this.
- `sandbox-303.json` and `sandbox-reported-202.json`: captured from the same sandbox on 2026-12-26, with nothing removed or changed. The first is the answer to a clearance with `Clearance-Status: 0`, and the second is the answer to the same invoice when it was reported. The live test `report_invoice_while_clearance_is_disabled` checks that the sandbox still answers like this.
- `synthetic-200.json`: **not from ZATCA.** It is the cleared invoice of the sandbox, signed again by a test with a P-256 key whose certificate (`synthetic-certificate.txt`) is in the XML. The simulation environment signs in this way. The key is 32 bytes of the value 7. After a change, run `UPDATE_CLEARANCE_FIXTURE=1 cargo test -p fatoora-core --lib the_synthetic_fixture`.
- `specification-303.json`: **not captured.** It is the example for HTTP 303 in ZATCA's API specification of the sandbox (release 2.1.0, read on 2026-12-26), with its spelling mistake.

What is confirmed and what is not: `docs/development/cleared-invoice-evidence.md` and, for HTTP 303, `docs/development/clearance-disabled-evidence.md`.
