# Environments

Source: https://docs.fatoority.com/cli/reference/configuration/

| Environment | Use it for | Address |
| --- | --- | --- |
| Non-production | Development, in the sandbox | `https://gw-fatoora.zatca.gov.sa/e-invoicing/developer-portal/` |
| Simulation | A full rehearsal | `https://gw-fatoora.zatca.gov.sa/e-invoicing/simulation/` |
| Production | Live invoices | `https://gw-fatoora.zatca.gov.sa/e-invoicing/core/` |

Use the same environment for the CSR, the credentials and the requests.
Validation and signing do not depend on the environment.

## Choose one

| Command | How it chooses |
| --- | --- |
| `fatoora csr` | `--env`, for the certificate template in the CSR |
| `fatoora prehash --csr-config` | `--env`, the same value as for `csr` |

`--env` takes `non-production`, `simulation` or `production`. The default is
`non-production`. The other commands give the same result in every environment.

## See also

- [CSR and keys](https://docs.fatoority.com/cli/guides/csr/)
- [Send an invoice to ZATCA](https://docs.fatoority.com/cli/guides/api/)
