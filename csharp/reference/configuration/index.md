# Environments

Source: https://docs.fatoority.com/csharp/reference/configuration/

| Environment | Use it for | Address |
| --- | --- | --- |
| Non-production | Development, in the sandbox | `https://gw-fatoora.zatca.gov.sa/e-invoicing/developer-portal/` |
| Simulation | A full rehearsal | `https://gw-fatoora.zatca.gov.sa/e-invoicing/simulation/` |
| Production | Live invoices | `https://gw-fatoora.zatca.gov.sa/e-invoicing/core/` |

Use the same environment for the CSR, the credentials and the requests.
A client refuses credentials that were made for another environment, before it sends anything.
Validation and signing do not depend on the environment.

## Choose one

```csharp
using Fatoora;

using var config = Config.Create(ZatcaEnvironment.Simulation);
```

The values are `ZatcaEnvironment.NonProduction`, `Simulation` and `Production`. There is no
default. `config.Env` returns the environment. The type is not called `Environment`,
because that would clash with `System.Environment`.

To test against your own server, [set the endpoint of the client](https://docs.fatoority.com/csharp/reference/api-client/#endpoint). It
replaces the address above.

## See also

- [CSR and keys](https://docs.fatoority.com/csharp/reference/csr/)
- [Send an invoice to ZATCA](https://docs.fatoority.com/csharp/guides/api/)
