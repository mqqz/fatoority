# Environments

Source: https://docs.fatoority.com/rust/reference/configuration/

| Environment | Use it for | Address |
| --- | --- | --- |
| Non-production | Development, in the sandbox | `https://gw-fatoora.zatca.gov.sa/e-invoicing/developer-portal/` |
| Simulation | A full rehearsal | `https://gw-fatoora.zatca.gov.sa/e-invoicing/simulation/` |
| Production | Live invoices | `https://gw-fatoora.zatca.gov.sa/e-invoicing/core/` |

Use the same environment for the CSR, the credentials and the requests.
A client refuses credentials that were made for another environment, before it sends anything.
Validation and signing do not depend on the environment.

## Choose one

```rust
use fatoora_core::api::ZatcaClient;
use fatoora_core::config::Environment;

let client = ZatcaClient::new(Environment::Simulation)?;
```

| Call | Returns |
| --- | --- |
| `Config::new(env)` | A `Config`, which the client also takes. `Config::default()` is non-production. |
| `config.env()` | The `Environment` |
| `"simulation".parse::<Environment>()` | `Result<Environment, EnvironmentParseError>`. Accepts `non_production`, `simulation` and `production` in any case. |
| `env.as_str()` | The same text, in lower case |
| `env.endpoint_url()` | The address above |

The values are `Environment::NonProduction`, `Simulation` and `Production`.

To test against your own server, [set the endpoint of the client](https://docs.fatoority.com/rust/reference/api-client/#endpoint). It
replaces the address above.

## See also

- [CSR and keys](https://docs.fatoority.com/rust/reference/csr/)
- [Send an invoice to ZATCA](https://docs.fatoority.com/rust/guides/api/)
