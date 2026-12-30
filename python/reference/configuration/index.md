# Environments

Source: https://docs.fatoority.com/python/reference/configuration/

| Environment | Use it for | Address |
| --- | --- | --- |
| Non-production | Development, in the sandbox | `https://gw-fatoora.zatca.gov.sa/e-invoicing/developer-portal/` |
| Simulation | A full rehearsal | `https://gw-fatoora.zatca.gov.sa/e-invoicing/simulation/` |
| Production | Live invoices | `https://gw-fatoora.zatca.gov.sa/e-invoicing/core/` |

Use the same environment for the CSR, the credentials and the requests.
A client refuses credentials that were made for another environment, before it sends anything.
Validation and signing do not depend on the environment.

## Choose one

```python
from fatoora import Config, Environment

config = Config(Environment.SIMULATION)
```

The values are `Environment.NON_PRODUCTION`, `SIMULATION` and `PRODUCTION`. `Config()` is
non-production. `config.env` returns the environment. Close a configuration that you keep with
`with` or `close()`. One that you pass straight to a client, as in
`ZatcaClient(Config(Environment.SIMULATION))`, needs no closing.

To test against your own server, [set the endpoint of the client](https://docs.fatoority.com/python/reference/api-client/#endpoint). It
replaces the address above.

## See also

- [CSR and keys](https://docs.fatoority.com/python/reference/csr/)
- [Send an invoice to ZATCA](https://docs.fatoority.com/python/guides/api/)
