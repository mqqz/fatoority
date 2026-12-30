# Environments

Source: https://docs.fatoority.com/dart/reference/configuration/

| Environment | Use it for | Address |
| --- | --- | --- |
| Non-production | Development, in the sandbox | `https://gw-fatoora.zatca.gov.sa/e-invoicing/developer-portal/` |
| Simulation | A full rehearsal | `https://gw-fatoora.zatca.gov.sa/e-invoicing/simulation/` |
| Production | Live invoices | `https://gw-fatoora.zatca.gov.sa/e-invoicing/core/` |

Use the same environment for the CSR, the credentials and the requests.
A client refuses credentials that were made for another environment, before it sends anything.
Validation and signing do not depend on the environment.

## Choose one

Pass an `Environment` where it is needed: `Environment.nonProduction`, `simulation` or
`production`. There is no default.

| Call | Uses it for |
| --- | --- |
| `ZatcaClient(environment)` | The address of the requests |
| `properties.build(key, environment)` | The certificate template in the CSR |
| `ComplianceCsid(environment: ...)`, `ProductionCsid(environment: ...)` | Credentials you stored earlier |

To test against your own server, [set the endpoint of the client](https://docs.fatoority.com/dart/reference/api-client/#endpoint). It
replaces the address above.

## See also

- [CSR and keys](https://docs.fatoority.com/dart/reference/csr/)
- [Send an invoice to ZATCA](https://docs.fatoority.com/dart/guides/api/)
