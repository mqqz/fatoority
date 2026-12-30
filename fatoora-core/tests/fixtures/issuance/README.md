# Issuance

`first-invoice.xml` is synthetic: a simplified invoice at a device's first chain position (counter 1 and ZATCA's initial previous hash). The library built and signed it, with the public sample certificate and key of the ZATCA SDK in `sdk-parity/credentials`. ZATCA never received it. The tests of every language use it as an invoice that passes the checks before issuance.
