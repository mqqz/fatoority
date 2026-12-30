# Environments

Source: https://docs.fatoority.com/c/reference/configuration/

| Environment | Use it for | Address |
| --- | --- | --- |
| Non-production | Development, in the sandbox | `https://gw-fatoora.zatca.gov.sa/e-invoicing/developer-portal/` |
| Simulation | A full rehearsal | `https://gw-fatoora.zatca.gov.sa/e-invoicing/simulation/` |
| Production | Live invoices | `https://gw-fatoora.zatca.gov.sa/e-invoicing/core/` |

Use the same environment for the CSR, the credentials and the requests.
A client refuses credentials that were made for another environment, before it sends anything.
Validation and signing do not depend on the environment.

## Choose one

```c
FatooraConfig *config = NULL;
FatooraStatus status = fatoora_config_new(FATOORA_SIMULATION, &config, &error);
/* Create the client, then: */
fatoora_config_free(config);
```

The values are `FATOORA_NON_PRODUCTION`, `FATOORA_SIMULATION` and `FATOORA_PRODUCTION`. There
is no default, and any other value returns `FATOORA_INVALID_INPUT`. `fatoora_config_env`
reads the environment back.

To test against your own server, [set the endpoint of the client](https://docs.fatoority.com/c/reference/api-client/#endpoint). It
replaces the address above.

## See also

- [CSR and keys](https://docs.fatoority.com/c/reference/csr/)
- [Send an invoice to ZATCA](https://docs.fatoority.com/c/guides/api/)
