[All types](https://docs.fatoority.com/python/reference/api/)

# decode_renewal_response

Source: https://docs.fatoority.com/python/reference/api/decode_renewal_response/

Decode the response to a renewal, for example one stored before a restart.

`env` is the environment the request went to: the response does not say it. The body has the token and secret, so protect it like the credentials.

```python
decode_renewal_response(env: Environment, response: HttpResponse) -> RenewalOutcome
```
