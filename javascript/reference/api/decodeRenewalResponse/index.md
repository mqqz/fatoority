[All types](https://docs.fatoority.com/javascript/reference/api/)

# decodeRenewalResponse

Source: https://docs.fatoority.com/javascript/reference/api/decodeRenewalResponse/

Decode the response to a renewal, for example one stored before a restart. The result is the same as from the prepared request. `environment` is the one the request went to: the response does not say it. The body has the token and secret, so protect it like the credentials.

```ts
function decodeRenewalResponse(environment: Environment, response: HttpResponse): RenewalOutcome
```
