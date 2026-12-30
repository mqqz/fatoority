---
title: ZATCA Credentials and Renewal
description: Load ZATCA compliance and production credentials in {{ language }}, read the certificate in them, and handle every outcome of a renewal.
languages: [python, javascript, csharp, kotlin, java, dart, rust, c]
---

# Credentials and renewal

Credentials are a token and a secret for one [environment](configuration.md). The token also holds your certificate.
The guide shows how to [get your first ones](../guides/api.md#get-credentials).

| Kind | Use it to |
| --- | --- |
| Compliance credentials (CCSID) | Check sample invoices, and get production credentials |
| Production credentials (PCSID) | Report and clear invoices |

Keep the token and the secret in a secret store and out of your logs.

## Load and read them { #create }

=== "Rust"

    `ProductionCsid::new(env, request_id, token, secret)` creates production credentials, and
    `ComplianceCsid::new` compliance credentials. They are aliases for `CsidCredentials<Production>`
    and `CsidCredentials<Compliance>`. Arguments are `Environment`,
    `Option<String>`, and two `impl Into<String>` values.

    | Accessor | Returns |
    | --- | --- |
    | `credentials.env()` | `Environment` |
    | `credentials.request_id()` | `Option<&str>` |
    | `credentials.binary_security_token()` / `credentials.secret()` | `&str` |
    | `credentials.certificate()` | `Result<Certificate, CertificateError>`, read from the [binary security token](invoice-signing.md#binary-security-token) |

    `RenewalOutcome` is `ComplianceRequired(ComplianceCsid)` or `Renewed(ProductionCsid)`.

=== "Python"

    `ComplianceCsid(env: Environment, *, token: str, secret: str, request_id: Optional[str] = None)`
    builds compliance credentials from stored values; `ProductionCsid(...)` takes the
    same arguments. The `env` property is an `Environment`; `binary_security_token` and
    `secret` are `str`; `request_id` is `Optional[str]`, `None` when absent.
    The `certificate` property is the `Certificate` in the
    [binary security token](invoice-signing.md#binary-security-token).

    `RenewalOutcome` is `ComplianceRequired` or `Renewed`. Both have `credentials`: a
    `ComplianceCsid` or a `ProductionCsid`.

=== "JavaScript"

    `ComplianceCsid.create(environment, requestId, token, secret)` returns compliance
    credentials; `ProductionCsid.create` returns production credentials. Pass an `Environment`
    (`Environment.NonProduction`, `.Simulation`, or `.Production`), a string or `null`
    request ID, and string token/secret. The `env` property is the `Environment`;
    `binarySecurityToken` and `secret` are strings and `requestId` is a string or `null`.
    `certificate()` returns the `Certificate` in the
    [binary security token](invoice-signing.md#binary-security-token).

    `RenewalOutcome` is a plain object. Its `kind` is `'ComplianceRequired'` or `'Renewed'`, and its
    `credentials` are a `ComplianceCsid` or a `ProductionCsid`.

=== "C#"

    `ComplianceCsid.Create(environment, requestId, token, secret)` returns
    compliance credentials; `ProductionCsid.Create` returns production credentials.
    Pass a `ZatcaEnvironment` (`NonProduction`, `Simulation`, or `Production`), a
    nullable `string` request ID, and `string` token/secret. The `Env` property
    returns `ZatcaEnvironment`; `BinarySecurityToken` and `Secret` return `string`;
    `RequestId` returns `string?`.
    `Certificate()` returns the `Certificate` in the [binary security token](invoice-signing.md#binary-security-token).
    Dispose it.

    `RenewalOutcome` is a `RenewalOutcome.ComplianceRequired` or a `RenewalOutcome.Renewed`. Both
    have `Credentials`: a `ComplianceCsid` or a `ProductionCsid`. Dispose those; the outcome itself
    needs no `using`.

=== "Kotlin"

    `ComplianceCsid.create(environment, requestId, token, secret)` returns
    compliance credentials; `ProductionCsid.create` returns production credentials.
    Pass an `Environment` (`NonProduction`, `Simulation`, or `Production`), a nullable
    `String` request ID, and `String` token/secret. The `env` property is an
    `Environment`; `binarySecurityToken`, `secret` and the nullable `requestId` are
    `String` properties.
    `certificate()` returns the `Certificate` in the
    [binary security token](invoice-signing.md#binary-security-token). Close it.

    `RenewalOutcome` is a sealed class: `RenewalOutcome.ComplianceRequired` or
    `RenewalOutcome.Renewed`. Both have `credentials`: a `ComplianceCsid` or a `ProductionCsid`.
    Close those; the outcome itself has no `close`.

=== "Java"

    `ComplianceCsid.create(environment, requestId, token, secret)` returns
    compliance credentials; `ProductionCsid.create` returns production credentials.
    Pass an `Environment` (`NonProduction`, `Simulation`, or `Production`), a nullable
    `String` request ID, and `String` token/secret. `getEnv()` returns `Environment`;
    `getBinarySecurityToken()`, `getSecret()` and the nullable `getRequestId()`
    return `String`.
    `certificate()` returns the `Certificate` in the
    [binary security token](invoice-signing.md#binary-security-token). Close it.

    `RenewalOutcome` is a `RenewalOutcome.ComplianceRequired` or a `RenewalOutcome.Renewed`: check it with `instanceof`.
    Both have `getCredentials()`, which returns a `ComplianceCsid` or a `ProductionCsid`. Close those; the outcome itself
    has no `close`.

=== "Dart"

    `ComplianceCsid` and `ProductionCsid` share one constructor shape:
    `ProductionCsid(environment: ..., binarySecurityToken: ..., secret: ..., requestId: ...)`,
    where `requestId` is optional. The same names are properties.
    `certificate()` returns the `Certificate` in the
    [binary security token](invoice-signing.md#binary-security-token). Call `dispose()` on
    it when you finish.

    `RenewalOutcome` is a sealed class: `ComplianceRequired` or `Renewed`. Both have `credentials`:
    a `ComplianceCsid` or a `ProductionCsid`.

=== "C"

    ```c
    FatooraStatus fatoora_compliance_csid_new(
        FatooraEnvironment environment, const char *request_id, const char *token,
        const char *secret, FatooraComplianceCsid **out, FatooraError **error);
    FatooraStatus fatoora_production_csid_new(
        FatooraEnvironment environment, const char *request_id, const char *token,
        const char *secret, FatooraProductionCsid **out, FatooraError **error);
    FatooraStatus fatoora_renewal_outcome_compliance_csid(
        const FatooraRenewalOutcome *self, FatooraComplianceCsid **out, FatooraError **error);
    FatooraStatus fatoora_renewal_outcome_production_csid(
        const FatooraRenewalOutcome *self, FatooraProductionCsid **out, FatooraError **error);
    ```

    Environment values are `FATOORA_NON_PRODUCTION`, `FATOORA_SIMULATION`, and
    `FATOORA_PRODUCTION`. Any other enum value returns `FATOORA_INVALID_INPUT`.
    Use `NULL` for an absent request ID.

    Credential getters start with `fatoora_compliance_csid_` or
    `fatoora_production_csid_`, take `const` credential pointer, output pointer, and
    `FatooraError **error`. `env` writes `FatooraEnvironment`; `request_id`, `binary_security_token`,
    and `secret` write owned `char *`, with `NULL` for absent request ID.
    `certificate` writes an owned `FatooraCertificate *`, read from the
    [binary security token](invoice-signing.md#binary-security-token); free it with
    `fatoora_certificate_free`.

    A `FatooraRenewalOutcome` has compliance or production credentials. The getter for the other
    kind writes `NULL` and returns `FATOORA_OK`.

## Renew them { #renewal }

You renew with your current production credentials, a new CSR and an OTP. [The guide](../guides/renewal.md) has the
steps and the code. You get one of two outcomes:

| Outcome | ZATCA's response | Credentials | What to do |
| --- | --- | --- | --- |
| Compliance required | HTTP 428, `NOT_COMPLIANT` | Compliance | Check your sample invoices, then get the production credentials |
| Renewed | HTTP 200, `ISSUED` | Production | Use them |

Expect compliance credentials, because the new certificate has to pass the same checks as the
first one did. **You cannot report or clear invoices with these credentials.** The
[sandbox](configuration.md) skips the checks and renews at once, so your own tests there never
reach the first case. The certificate it renews to is a sample that does not match your key, so
you cannot sign with it.

Keep the old credentials until you have the new production credentials. Then replace the key, the certificate and the
secret together. ZATCA revokes the old ones.

## When the response is lost or not clear { #unclear-renewal }

**Get a new OTP and ask again.** ZATCA takes an OTP only once, also for a request that failed, so the same request does
not work a second time. This goes for your first credentials and for a renewal:

| You get | What happened |
| --- | --- |
| {% if slug == "rust" %}`ZatcaError::CredentialsResponseLost`{% else %}A network error of the type [`api_credentials_response_lost`](errors.md#details){% endif %} | No response arrived, or it broke off. If it had credentials, they are lost. The error is not transient and does not ask you to send again. |
| {% if slug == "rust" %}`ZatcaError::RenewalResponse`{% else %}An error of the type [`api_renewal_response`](errors.md#details){% endif %} | The status and ZATCA's `dispositionMessage` do not match, or the request ID, token or secret is missing. The error says what is wrong, but never shows the token or the secret. |
| HTTP 429 or 5xx | Not transient either, unlike for an invoice. Wait if the error says how long, then ask again. |

{% if slug in ("javascript", "dart") %}
This client cannot tell a connection that failed from a response that did not arrive, so you get
the first error for both. If nothing was sent, the OTP is still good.

{% endif %}
The exchange of compliance credentials for production credentials has no OTP, so you can send that request again.

After a lost renewal, the old credentials may be gone as well. They are expected to keep working if the lost response
asked for compliance checks, because ZATCA revokes them when it issues the final ones. If it had the final ones, as in
the sandbox, the old ones are revoked. The device list of the Fatoora portal shows the state of the device.

To keep ZATCA's response whatever it says, [send the request in steps](stored-responses.md#send) and store the response
before you decode it.

## What we could not confirm { #not-confirmed }

The exact HTTP 428 response, and how production renews. ZATCA's staff describe both, but the responses we have ourselves
are from the sandbox. [What we found](https://docs.fatoority.com/development/renewal-evidence/) has all the sources.
