# Credentials and renewal

Source: https://docs.fatoority.com/rust/reference/credentials/

Credentials are a token and a secret for one [environment](https://docs.fatoority.com/rust/reference/configuration/). The token also holds your certificate.
The guide shows how to [get your first ones](https://docs.fatoority.com/rust/guides/api/#get-credentials).

| Kind | Use it to |
| --- | --- |
| Compliance credentials (CCSID) | Check sample invoices, and get production credentials |
| Production credentials (PCSID) | Report and clear invoices |

Keep the token and the secret in a secret store and out of your logs.

## Load and read them

`ProductionCsid::new(env, request_id, token, secret)` creates production credentials, and
`ComplianceCsid::new` compliance credentials. They are aliases for `CsidCredentials<Production>`
and `CsidCredentials<Compliance>`. Arguments are `Environment`,
`Option<String>`, and two `impl Into<String>` values.

| Accessor | Returns |
| --- | --- |
| `credentials.env()` | `Environment` |
| `credentials.request_id()` | `Option<&str>` |
| `credentials.binary_security_token()` / `credentials.secret()` | `&str` |
| `credentials.certificate()` | `Result<Certificate, CertificateError>`, read from the [binary security token](https://docs.fatoority.com/rust/reference/invoice-signing/#binary-security-token) |

`RenewalOutcome` is `ComplianceRequired(ComplianceCsid)` or `Renewed(ProductionCsid)`.

## Renew them

You renew with your current production credentials, a new CSR and an OTP. [The guide](https://docs.fatoority.com/rust/guides/renewal/) has the
steps and the code. You get one of two outcomes:

| Outcome | ZATCA's response | Credentials | What to do |
| --- | --- | --- | --- |
| Compliance required | HTTP 428, `NOT_COMPLIANT` | Compliance | Check your sample invoices, then get the production credentials |
| Renewed | HTTP 200, `ISSUED` | Production | Use them |

Expect compliance credentials, because the new certificate has to pass the same checks as the
first one did. **You cannot report or clear invoices with these credentials.** The
[sandbox](https://docs.fatoority.com/rust/reference/configuration/) skips the checks and renews at once, so your own tests there never
reach the first case. The certificate it renews to is a sample that does not match your key, so
you cannot sign with it.

Keep the old credentials until you have the new production credentials. Then replace the key, the certificate and the
secret together. ZATCA revokes the old ones.

## When the response is lost or not clear

**Get a new OTP and ask again.** ZATCA takes an OTP only once, also for a request that failed, so the same request does
not work a second time. This goes for your first credentials and for a renewal:

| You get | What happened |
| --- | --- |
| `ZatcaError::CredentialsResponseLost` | No response arrived, or it broke off. If it had credentials, they are lost. The error is not transient and does not ask you to send again. |
| `ZatcaError::RenewalResponse` | The status and ZATCA's `dispositionMessage` do not match, or the request ID, token or secret is missing. The error says what is wrong, but never shows the token or the secret. |
| HTTP 429 or 5xx | Not transient either, unlike for an invoice. Wait if the error says how long, then ask again. |

The exchange of compliance credentials for production credentials has no OTP, so you can send that request again.

After a lost renewal, the old credentials may be gone as well. They are expected to keep working if the lost response
asked for compliance checks, because ZATCA revokes them when it issues the final ones. If it had the final ones, as in
the sandbox, the old ones are revoked. The device list of the Fatoora portal shows the state of the device.

To keep ZATCA's response whatever it says, [send the request in steps](https://docs.fatoority.com/rust/reference/stored-responses/#send) and store the response
before you decode it.

## What we could not confirm

The exact HTTP 428 response, and how production renews. ZATCA's staff describe both, but the responses we have ourselves
are from the sandbox. [What we found](https://docs.fatoority.com/development/renewal-evidence/) has all the sources.
