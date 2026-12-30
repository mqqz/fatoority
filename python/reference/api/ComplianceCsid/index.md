[All types](https://docs.fatoority.com/python/reference/api/)

# ComplianceCsid

Source: https://docs.fatoority.com/python/reference/api/ComplianceCsid/

Compliance CSID credentials, returned by `ZatcaClient.request_compliance_csid` and, for most renewals, in `ComplianceRequired`.

## Constructor

### `_Csid`

```python
_Csid(env: Environment, *, token: str, secret: str, request_id: Optional[str]=None)
```

Credentials from stored values: the `binary_security_token` and `secret` ZATCA issued, and its optional request ID.

## Create

### `decode_response`

```python
decode_response(env: Environment, response: HttpResponse) -> ComplianceCsid
```

Decode the response to a compliance credential request, for example one stored before a restart:

```python
response = HttpResponse(status, headers, body, is_complete=is_complete, exceeded_limit=limit)
credentials = ComplianceCsid.decode_response(env, response)
```

`env` is the environment the request went to: the response does not say it. The body has the token and secret, so protect it like the credentials.

## Properties

| Property |
| --- |
| `request_id: Optional[str]` The ZATCA request ID, or `None` when the credentials have none. |
| `env: Environment` |
| `binary_security_token: str` |
| `secret: str` |
| `certificate: Certificate` The certificate in `binary_security_token`, to sign invoices with or to check its expiry. Raises `InvalidInputError` when the token does not hold one. |

## Methods

### `close`

```python
close() -> None
```

Release the native object. Safe to call twice; `with` calls it for you.
