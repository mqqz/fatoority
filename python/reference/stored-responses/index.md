# Store and decode responses

Source: https://docs.fatoority.com/python/reference/stored-responses/

If your program stops after ZATCA responded, it does not have to send the invoice again to know the
result. Store the response, and read it again whenever you need it.

## Store and read a response

| Store | Why |
| --- | --- |
| The operation: reporting, clearance, compliance check or standard reporting | The body does not say which request it belongs to, and the same response can mean different things. HTTP 409 is a duplicate for reporting, which is for simplified invoices, and an error for the others. |
| The HTTP status | A duplicate, for example, only shows in the status. Its body can be empty. |
| The body, byte for byte | It has everything else |
| Whether the body is complete | The connection can break in the middle. What arrived is not ZATCA's whole response, but it shows that ZATCA responded. |
| The limit that the body exceeded, if it did | The same request gets a response that is too large again, until you raise the limit |
| How long the server asks you to wait, if it says | An error such as HTTP 429 has it from the headers, not from the body |

Reading needs no client, no credentials and no invoice, and sends nothing. You get the same
response as the first time, or the same kind of error. If the body claims to have another status or operation, that is
ignored: only the values you stored count.

Save this file, or [download it](https://docs.fatoority.com/assets/examples/python/recovery.py):

```python title="recovery.py"
import json
from pathlib import Path

from fatoora import HttpResponse, InvoiceOperation, ValidationResponse

BODY, DETAILS = Path("response.body"), Path("response.txt")

def store(operation: InvoiceOperation, response: HttpResponse) -> None:
    """Keep an answer, also one that broke off or is too large. A database row with six columns works as well."""
    BODY.write_bytes(response.body)
    wait = response.retry_after
    DETAILS.write_text(json.dumps([
        operation.name, response.status, response.is_complete, response.exceeded_limit,
        None if wait is None else int(wait.total_seconds())]))

def load() -> ValidationResponse:
    """Read the answer again. This needs no client, invoice or credentials.

    An incomplete answer raises the same kind of error as before, and never gives the outcome of the
    part that arrived.
    """
    operation, status, is_complete, exceeded_limit, wait = json.loads(DETAILS.read_text())
    # An error keeps how long the server asked you to wait.
    headers = {} if wait is None else {"Retry-After": str(wait)}
    response = HttpResponse(status, headers, BODY.read_bytes(),
                            is_complete=is_complete, exceeded_limit=exceeded_limit)
    return ValidationResponse.decode_response(InvoiceOperation[operation], response)

if DETAILS.exists():
    response = load()
    print("Outcome:", response.outcome.name)
    for message in response.validation_results.warning_messages:
        print("Warning:", message.code)
else:
    # ``client.send(request)`` gives you ZATCA's answer. We made this one up.
    body = b"""{"validationResults": {"status": "WARNING", "warningMessages": [{"code": "BR-KSA-98"}]},
                "reportingStatus": "REPORTED"}"""
    store(InvoiceOperation.REPORTING, HttpResponse(200, {}, body))
    print("Stored the answer. Run this again to read it.")

```

Run it:

```sh
python recovery.py
```

You should see:

```text
Stored the answer. Run this again to read it.
```

Run it a second time to see the outcome.

Reading a stored response does not prove that it came from ZATCA. Protect your storage from changes.

## Keep the response before you decode it

`client.report_simplified_invoice`
and the other calls only give you the decoded result. To get the response itself, prepare the request, send it and
decode the response in three steps. `store` is the function of the example above:

```python
request = client.prepare_report_simplified_invoice(invoice, credentials)
response = client.send(request)
store(request.operation, response)
result = request.decode_response(response)
```

Sending gives you a response for **every** HTTP status, so you can also store a refusal. The error comes when
you decode it.

Sending gives you a response for **every** HTTP status, so you can also store a refusal. The error comes when
you decode it.

| On the response | Content |
| --- | --- |
| `status` | The HTTP status |
| `body` | The bytes of the body, unchanged. If the body is not complete, the part that arrived. |
| `is_complete` | Whether the whole body arrived. If you store a response that broke off, [store this too](https://docs.fatoority.com/python/reference/stored-responses/#incomplete-responses). |
| `exceeded_limit` | The limit in bytes, if the body was not read to the end because it is larger. Nothing for a complete body and for one that broke off. [Store this too](https://docs.fatoority.com/python/reference/stored-responses/#incomplete-responses). |
| `headers` and `header(name)` | All headers. If the gateway sends a request ID, it is here, and it helps when you ask ZATCA for support. |
| `retry_after` | How long the server asks you to wait, from the `Retry-After` header, if it is there |

A request only goes to the address it was prepared for. A client with another endpoint refuses it.

## A response that broke off

A response without its whole body still has a status, and that can tell you what to do next. Store it too, with
the fact that it is not complete and the limit that it exceeded, and give both back when you decode it:

```python
headers = {} if retry_after is None else {"Retry-After": str(retry_after)}  # seconds
response = HttpResponse(status, headers, body, is_complete=is_complete, exceeded_limit=exceeded_limit)
result = ValidationResponse.decode_response(operation, response)
```

An incomplete response is never accepted and never a duplicate. If the body matters, you get a `NetworkError`, of the type `api_response_read` or `api_response_too_large`. The same request
can get the whole body after the first, and gets the second again until you
[raise the limit](https://docs.fatoority.com/python/reference/api-client/#client-settings). If the body does not matter, such as for HTTP 503, you get the error
of the status. The error [says whether to send the same signed XML again](https://docs.fatoority.com/python/reference/send-again/).

## Responses with credentials

You can store the response to a request for credentials too. Instead of the operation, store two things that it does
not say:

| Store | Why |
| --- | --- |
| What you asked for: compliance credentials, production credentials or a renewal | Each has [its own function](https://docs.fatoority.com/python/reference/stored-responses/#stored-response-functions) to read the response, and **more than one can read the same successful body**. The wrong one can give you compliance credentials as production ones, without an error. |
| The [environment](https://docs.fatoority.com/python/reference/configuration/) | The credentials only work there. The prepared request has it. |

The other values are the same. Make the response from them [as above](https://docs.fatoority.com/python/reference/stored-responses/#incomplete-responses), then use the function of
the request. Here for production credentials:

```python
credentials = ProductionCsid.decode_response(env, response)
```

You get the same credentials or the same kind of error as from the prepared request. If part of a body with
credentials is missing, you get an error. For a request with an OTP the credentials are lost:
[ask again with a new OTP](https://docs.fatoority.com/python/reference/credentials/#unclear-renewal). The exchange for production credentials has no OTP, so send the same
request again. If the body was above the limit, raise the limit first.

The body has the token and the secret, so **store it as carefully as a password**, also if it broke off.

## Your own HTTP code

To use your own HTTP client, pass one to the
[asynchronous client](https://docs.fatoority.com/python/reference/package/#asynchronous-client), or
prepare a request, send its method, address, headers and body unchanged, and decode the response:

- Decode failures too, and do not follow redirects.
- Do not log the headers: they contain your credentials.
- The endpoint is part of the address. The other [settings](https://docs.fatoority.com/python/reference/api-client/#client-settings) do not apply: time limits, the
  size of the response and repeated requests are up to your code.
- Give the library the headers of the response too. Only they say how long to wait before you
  [send the invoice again](https://docs.fatoority.com/python/reference/send-again/).
- If the response broke off, [say so](https://docs.fatoority.com/python/reference/stored-responses/#incomplete-responses) when you make it.

```python
# `reply` is a response of httpx.
response = HttpResponse(reply.status_code, reply.headers, reply.content)
result = request.decode_response(response)
```

## Prepared requests

Prefix each HTTP method above with `prepare_` and use the same arguments. These methods send
nothing. They return an `InvoiceRequest` for invoices, and a `ComplianceRequest`,
`ProductionRequest` or `RenewalRequest` for credentials.

| Member | Value |
| --- | --- |
| `client.send(request)` | `HttpResponse`: [the response as it came](https://docs.fatoority.com/python/reference/stored-responses/#send) |
| `request.decode_response(response)` | What the HTTP method returns, from an `HttpResponse` |
| `HttpResponse(status: int, headers, body: bytes, *, is_complete: bool = True, exceeded_limit: int | None = None)` | A response to [your own HTTP client](https://docs.fatoority.com/python/reference/stored-responses/#http-failures-and-custom-transport). `headers` has `items()`, like those of most HTTP libraries, or is pairs of a name and a value. |
| `request.method` / `url` / `body` | `str` / `str` / `bytes` |
| `request.headers` | `list[tuple[str, str]]`. They contain your credentials, so do not log them. |
| `request.operation` | The `InvoiceOperation` of an `InvoiceRequest` |
| `request.env` | The `Environment` of the others |

## Functions for stored responses

| Function | Returns |
| --- | --- |
| `ValidationResponse.decode_response(operation: InvoiceOperation, response: HttpResponse)` | `ValidationResponse` |
| `ComplianceCsid.decode_response(env: Environment, response: HttpResponse)` | `ComplianceCsid` |
| `ProductionCsid.decode_response(env: Environment, response: HttpResponse)` | `ProductionCsid` |
| `decode_renewal_response(env: Environment, response: HttpResponse)` | `RenewalOutcome` |

`InvoiceOperation` is `REPORTING`, `CLEARANCE`, `COMPLIANCE` or `STANDARD_REPORTING`. The functions raise the same errors
as the client, a `ValueError` for a number that is not in the enum, and a `TypeError` for a member
of another enum. Make the `HttpResponse` [from what you stored](https://docs.fatoority.com/python/reference/stored-responses/#incomplete-responses). See [Reading a stored response](https://docs.fatoority.com/python/reference/stored-responses/#stored-responses).
