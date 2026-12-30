# Upgrade from 0.7 to 0.8

Source: https://docs.fatoority.com/cli/upgrading/0.8/

Download the 0.8 archive, or run `cargo install fatoora-cli`. Your existing commands
keep working, with one exception: `sign` now refuses an expired certificate, and a
private key that does not belong to the certificate.

New in 0.8:

- [`prehash`](https://docs.fatoority.com/cli/reference/commands/#prehash), and `--signature` for `sign` and `csr`,
  so the key can stay in an HSM or KMS
- [`cert-info`](https://docs.fatoority.com/cli/reference/commands/#cert-info) to see when a certificate expires
- `csr --env`, to create a CSR for simulation or production
