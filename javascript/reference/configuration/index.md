# Environments

Source: https://docs.fatoority.com/javascript/reference/configuration/

| Environment | Use it for | Address |
| --- | --- | --- |
| Non-production | Development, in the sandbox | `https://gw-fatoora.zatca.gov.sa/e-invoicing/developer-portal/` |
| Simulation | A full rehearsal | `https://gw-fatoora.zatca.gov.sa/e-invoicing/simulation/` |
| Production | Live invoices | `https://gw-fatoora.zatca.gov.sa/e-invoicing/core/` |

Use the same environment for the CSR, the credentials and the requests.
A client refuses credentials that were made for another environment, before it sends anything.
Validation and signing do not depend on the environment.

## Choose one

```js
import { Config, Environment } from 'fatoority';

const config = Config.create(Environment.Simulation);
```

The values are `Environment.NonProduction`, `Simulation` and `Production`. There is no
default. `config.env` returns the environment, and its `.value` is the name as text.

To test against your own server, [set the endpoint of the client](https://docs.fatoority.com/javascript/reference/api-client/#endpoint). It
replaces the address above.

## See also

- [CSR and keys](https://docs.fatoority.com/javascript/reference/csr/)
- [Send an invoice to ZATCA](https://docs.fatoority.com/javascript/guides/api/)
