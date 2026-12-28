---
title: ZATCA API Environments and URLs
description: The ZATCA sandbox, simulation and production environments, their addresses, and how to choose one in {{ language }}.
---

# Environments

| Environment | Use it for | Address |
| --- | --- | --- |
| Non-production | Development, in the sandbox | `https://gw-fatoora.zatca.gov.sa/e-invoicing/developer-portal/` |
| Simulation | A full rehearsal | `https://gw-fatoora.zatca.gov.sa/e-invoicing/simulation/` |
| Production | Live invoices | `https://gw-fatoora.zatca.gov.sa/e-invoicing/core/` |

Use the same environment for the CSR, the credentials and the requests.
{% if slug != "cli" %}
A client refuses credentials that were made for another environment, before it sends anything.
{% endif %}
Validation and signing do not depend on the environment.

## Choose one

=== "Rust"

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

=== "Python"

    ```python
    from fatoora import Config, Environment

    config = Config(Environment.SIMULATION)
    ```

    The values are `Environment.NON_PRODUCTION`, `SIMULATION` and `PRODUCTION`. `Config()` is
    non-production. `config.env` returns the environment. Close a configuration that you keep with
    `with` or `close()`. One that you pass straight to a client, as in
    `ZatcaClient(Config(Environment.SIMULATION))`, needs no closing.

=== "JavaScript"

    ```js
    import { Config, Environment } from 'fatoority';

    const config = Config.create(Environment.Simulation);
    ```

    The values are `Environment.NonProduction`, `Simulation` and `Production`. There is no
    default. `config.env` returns the environment, and its `.value` is the name as text.

=== "C#"

    ```csharp
    using Fatoora;

    using var config = Config.Create(ZatcaEnvironment.Simulation);
    ```

    The values are `ZatcaEnvironment.NonProduction`, `Simulation` and `Production`. There is no
    default. `config.Env` returns the environment. The type is not called `Environment`,
    because that would clash with `System.Environment`.

=== "Kotlin"

    ```kotlin
    import com.fatoora.*

    Config.create(Environment.Simulation).use { config -> /* create the client */ }
    ```

    The values are `Environment.NonProduction`, `Simulation` and `Production`. There is no
    default. `config.env` returns the environment.

=== "Java"

    ```java
    import com.fatoora.*;

    try (Config config = Config.create(Environment.Simulation)) {
        // Create the client.
    }
    ```

    The values are `Environment.NonProduction`, `Simulation` and `Production`. There is no
    default. `config.getEnv()` returns the environment.

=== "Dart"

    Pass an `Environment` where it is needed: `Environment.nonProduction`, `simulation` or
    `production`. There is no default.

    | Call | Uses it for |
    | --- | --- |
    | `ZatcaClient(environment)` | The address of the requests |
    | `properties.build(key, environment)` | The certificate template in the CSR |
    | `ComplianceCsid(environment: ...)`, `ProductionCsid(environment: ...)` | Credentials you stored earlier |

=== "C"

    ```c
    FatooraConfig *config = NULL;
    FatooraStatus status = fatoora_config_new(FATOORA_SIMULATION, &config, &error);
    /* Create the client, then: */
    fatoora_config_free(config);
    ```

    The values are `FATOORA_NON_PRODUCTION`, `FATOORA_SIMULATION` and `FATOORA_PRODUCTION`. There
    is no default, and any other value returns `FATOORA_INVALID_INPUT`. `fatoora_config_env`
    reads the environment back.

=== "CLI"

    | Command | How it chooses |
    | --- | --- |
    | `fatoora csr` | `--env`, for the certificate template in the CSR |
    | `fatoora prehash --csr-config` | `--env`, the same value as for `csr` |

    `--env` takes `non-production`, `simulation` or `production`. The default is
    `non-production`. The other commands give the same result in every environment.

{% if slug != "cli" %}
To test against your own server, [set the endpoint of the client](api-client.md#endpoint). It
replaces the address above.
{% endif %}

## See also

- [CSR and keys]({{ "csr.md" if exists("reference/csr.md") else "../guides/csr.md" }})
- [Send an invoice to ZATCA](../guides/api.md)
