# Credentials and renewal

Source: https://docs.fatoority.com/javascript/reference/credentials/

Credentials are a token and a secret for one [environment](https://docs.fatoority.com/javascript/reference/configuration/). The token also holds your certificate.
The guide shows how to [get your first ones](https://docs.fatoority.com/javascript/guides/api/#get-credentials).

| Kind | Use it to |
| --- | --- |
| Compliance credentials (CCSID) | Check sample invoices, and get production credentials |
| Production credentials (PCSID) | Report and clear invoices |

Keep the token and the secret in a secret store and out of your logs.

## Load and read them

`ComplianceCsid.create(environment, requestId, token, secret)` returns compliance
credentials; `ProductionCsid.create` returns production credentials. Pass an `Environment`
(`Environment.NonProduction`, `.Simulation`, or `.Production`), a string or `null`
request ID, and string token/secret. The `env` property is the `Environment`;
`binarySecurityToken` and `secret` are strings and `requestId` is a string or `null`.
`certificate()` returns the `Certificate` in the
[binary security token](https://docs.fatoority.com/javascript/reference/invoice-signing/#binary-security-token).

`RenewalOutcome` is a plain object. Its `kind` is `'ComplianceRequired'` or `'Renewed'`, and its
`credentials` are a `ComplianceCsid` or a `ProductionCsid`.

## Renew them

You renew with your current production credentials, a new CSR and an OTP. [The guide](https://docs.fatoority.com/javascript/guides/renewal/) has the
steps and the code. You get one of two outcomes:

| Outcome | ZATCA's response | Credentials | What to do |
| --- | --- | --- | --- |
| Compliance required | HTTP 428, `NOT_COMPLIANT` | Compliance | Check your sample invoices, then get the production credentials |
| Renewed | HTTP 200, `ISSUED` | Production | Use them |

Expect compliance credentials, because the new certificate has to pass the same checks as the
first one did. **You cannot report or clear invoices with these credentials.** The
[sandbox](https://docs.fatoority.com/javascript/reference/configuration/) skips the checks and renews at once, so your own tests there never
reach the first case. The certificate it renews to is a sample that does not match your key, so
you cannot sign with it.

Keep the old credentials until you have the new production credentials. Then replace the key, the certificate and the
secret together. ZATCA revokes the old ones.

## When the response is lost or not clear

**Get a new OTP and ask again.** ZATCA takes an OTP only once, also for a request that failed, so the same request does
not work a second time. This goes for your first credentials and for a renewal:

| You get | What happened |
| --- | --- |
| A network error of the type [`api_credentials_response_lost`](https://docs.fatoority.com/javascript/reference/errors/#details) | No response arrived, or it broke off. If it had credentials, they are lost. The error is not transient and does not ask you to send again. |
| An error of the type [`api_renewal_response`](https://docs.fatoority.com/javascript/reference/errors/#details) | The status and ZATCA's `dispositionMessage` do not match, or the request ID, token or secret is missing. The error says what is wrong, but never shows the token or the secret. |
| HTTP 429 or 5xx | Not transient either, unlike for an invoice. Wait if the error says how long, then ask again. |

This client cannot tell a connection that failed from a response that did not arrive, so you get
the first error for both. If nothing was sent, the OTP is still good.

The exchange of compliance credentials for production credentials has no OTP, so you can send that request again.

After a lost renewal, the old credentials may be gone as well. They are expected to keep working if the lost response
asked for compliance checks, because ZATCA revokes them when it issues the final ones. If it had the final ones, as in
the sandbox, the old ones are revoked. The device list of the Fatoora portal shows the state of the device.

To keep ZATCA's response whatever it says, [send the request in steps](https://docs.fatoority.com/javascript/reference/stored-responses/#send) and store the response
before you decode it.

## What we could not confirm

The exact HTTP 428 response, and how production renews. ZATCA's staff describe both, but the responses we have ourselves
are from the sandbox. [What we found](https://docs.fatoority.com/development/renewal-evidence/) has all the sources.
