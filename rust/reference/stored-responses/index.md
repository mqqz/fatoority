# Store and decode responses

Source: https://docs.fatoority.com/rust/reference/stored-responses/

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

The example keeps the operation and the status as JSON, so add `serde_json`:

```sh
cargo add serde_json
```

Save this file, or [download it](https://docs.fatoority.com/assets/examples/rust/recovery.rs):

```rust title="src/main.rs"
use fatoora_core::api::{HttpResponse, InvoiceOperation, ValidationResponse};
use std::{error::Error, fs, path::Path};

/// What you need to read an answer again, next to its body.
type Details = (InvoiceOperation, u16, bool, Option<usize>, Option<u64>);

/// Keeps an answer, also one that broke off or is too large. A database row
/// with six columns works as well.
fn store(
    operation: InvoiceOperation,
    response: &HttpResponse,
) -> Result<(), Box<dyn Error>> {
    let details: Details = (
        operation,
        response.status(),
        response.is_complete(),
        response.exceeded_limit(),
        response.retry_after().map(|wait| wait.as_secs()),
    );
    fs::write("response.body", response.body())?;
    fs::write("response.json", serde_json::to_string(&details)?)?;
    Ok(())
}

/// Reads the answer again. This needs no client, invoice or credentials. An
/// incomplete answer gives the same kind of error as before, and never the
/// outcome of the part that arrived.
fn load() -> Result<ValidationResponse, Box<dyn Error>> {
    let (operation, status, is_complete, exceeded_limit, retry_after): Details =
        serde_json::from_str(&fs::read_to_string("response.json")?)?;
    // An error keeps how long the server asked you to wait.
    let headers = retry_after
        .map(|seconds| ("retry-after".to_owned(), seconds.to_string()));
    let mut response =
        HttpResponse::new(status, headers, fs::read("response.body")?);
    if let Some(limit) = exceeded_limit {
        response = response.too_large(limit);
    } else if !is_complete {
        response = response.interrupted("the stored answer broke off");
    }
    Ok(ValidationResponse::decode_response(operation, &response)?)
}

fn main() -> Result<(), Box<dyn Error>> {
    if Path::new("response.json").exists() {
        let response = load()?;
        println!("Outcome: {:?}", response.outcome());
        for message in response.validation_results().warning_messages() {
            println!("Warning: {}", message.code().unwrap_or("no code"));
        }
    } else {
        // `client.send(&request)` gives you ZATCA's
        // answer. We made this one up.
        let body = br#"{"validationResults": {"status": "WARNING", "warningMessages": [{"code": "BR-KSA-98"}]},
                        "reportingStatus": "REPORTED"}"#;
        store(
            InvoiceOperation::Reporting,
            &HttpResponse::new(200, [], body),
        )?;
        println!("Stored the answer. Run this again to read it.");
    }
    Ok(())
}

```

Run it:

```sh
cargo run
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

```rust
let request = client.prepare_report_simplified_invoice(
    &invoice, &credentials, None,
)?;
let response = client.send(&request).await?;
store(request.operation(), &response)?;
let result = request.decode_response(&response)?;
```

Sending gives you a response for **every** HTTP status, so you can also store a refusal. The error comes when
you decode it.

Sending gives you a response for **every** HTTP status, so you can also store a refusal. The error comes when
you decode it.

| On the response | Content |
| --- | --- |
| `status()` | The HTTP status |
| `body()` | The bytes of the body, unchanged. If the body is not complete, the part that arrived. |
| `is_complete()` | Whether the whole body arrived. If you store a response that broke off, [store this too](https://docs.fatoority.com/rust/reference/stored-responses/#incomplete-responses). |
| `exceeded_limit()` | The limit in bytes, if the body was not read to the end because it is larger. Nothing for a complete body and for one that broke off. [Store this too](https://docs.fatoority.com/rust/reference/stored-responses/#incomplete-responses). |
| `headers()` and `header(name)` | All headers. If the gateway sends a request ID, it is here, and it helps when you ask ZATCA for support. |
| `retry_after()` | How long the server asks you to wait, from the `Retry-After` header, if it is there |

A request only goes to the address it was prepared for. A client with another endpoint refuses it.

## A response that broke off

A response without its whole body still has a status, and that can tell you what to do next. Store it too, with
the fact that it is not complete and the limit that it exceeded, and give both back when you decode it:

```rust
let headers = retry_after.map(|seconds| ("retry-after".to_owned(), seconds.to_string()));
let mut response = HttpResponse::new(status, headers, body);
if let Some(limit) = exceeded_limit {
    response = response.too_large(limit);
} else if !is_complete {
    response = response.interrupted("the stored body is incomplete");
}
let result = ValidationResponse::decode_response(operation, &response);
```

An incomplete response is never accepted and never a duplicate. If the body matters, you get `ZatcaError::ResponseRead`, or `ResponseTooLarge` with the limit. The same request
can get the whole body after the first, and gets the second again until you
[raise the limit](https://docs.fatoority.com/rust/reference/api-client/#client-settings). If the body does not matter, such as for HTTP 503, you get the error
of the status. The error [says whether to send the same signed XML again](https://docs.fatoority.com/rust/reference/send-again/).

## Responses with credentials

You can store the response to a request for credentials too. Instead of the operation, store two things that it does
not say:

| Store | Why |
| --- | --- |
| What you asked for: compliance credentials, production credentials or a renewal | Each has [its own function](https://docs.fatoority.com/rust/reference/stored-responses/#stored-response-functions) to read the response, and **more than one can read the same successful body**. The wrong one can give you compliance credentials as production ones, without an error. |
| The [environment](https://docs.fatoority.com/rust/reference/configuration/) | The credentials only work there. The prepared request has it. |

The other values are the same. Make the response from them [as above](https://docs.fatoority.com/rust/reference/stored-responses/#incomplete-responses), then use the function of
the request. Here for production credentials:

```rust
let credentials = ProductionCsid::decode_response(env, &response)?;
```

You get the same credentials or the same kind of error as from the prepared request. If part of a body with
credentials is missing, you get an error. For a request with an OTP the credentials are lost:
[ask again with a new OTP](https://docs.fatoority.com/rust/reference/credentials/#unclear-renewal). The exchange for production credentials has no OTP, so send the same
request again. If the body was above the limit, raise the limit first.

The body has the token and the secret, so **store it as carefully as a password**, also if it broke off.

## Your own HTTP code

To send requests with your own HTTP code,
prepare a request, send its method, address, headers and body unchanged, and decode the response:

- Decode failures too, and do not follow redirects.
- Do not log the headers: they contain your credentials.
- The endpoint is part of the address. The other [settings](https://docs.fatoority.com/rust/reference/api-client/#client-settings) do not apply: time limits, the
  size of the response and repeated requests are up to your code.
- Give the library the headers of the response too. Only they say how long to wait before you
  [send the invoice again](https://docs.fatoority.com/rust/reference/send-again/).
- If the response broke off, [say so](https://docs.fatoority.com/rust/reference/stored-responses/#incomplete-responses) when you make it.

```rust
let response = HttpResponse::new(status, headers, body); // headers: pairs of a name and a value
let result = request.decode_response(&response)?;
```

## Prepared requests

Prefix each HTTP method above with `prepare_` and use the same arguments. These
synchronous methods return `Result<ComplianceRequest, ZatcaError>` for CSR issuance,
`Result<ProductionRequest, ZatcaError>` for production issuance,
`Result<RenewalRequest, ZatcaError>` for renewal, and
`Result<InvoiceRequest, ZatcaError>` for invoice operations.

`prepared.request()` borrows an `HttpRequest`. Its `method()` and `url()` return
`&str`, `headers()` returns `&[(String, String)]`, and `body()` returns `&[u8]`.
`operation()` on an `InvoiceRequest` returns its `InvoiceOperation`, and `env()` on the other
requests returns their `Environment`.
`client.send(&prepared)` returns `Result<HttpResponse, ZatcaError>` after `.await`. It takes any
`&impl AsRef<HttpRequest>`, so a prepared request or its `HttpRequest`.
`prepared.decode_response(&response)` decodes [what it returns](https://docs.fatoority.com/rust/reference/stored-responses/#send) to the corresponding response,
credentials or `RenewalOutcome` in `Result<_, ZatcaError>`. `decode(status, body)` of 0.8 is deprecated.
`HttpResponse::new(status, headers, body)` makes one yourself, from
[your own HTTP client](https://docs.fatoority.com/rust/reference/stored-responses/#http-failures-and-custom-transport) or for a test. The request owns its data, so it can outlive the client, invoice and credentials.

## Functions for stored responses

| Function | Returns |
| --- | --- |
| `ValidationResponse::decode_response(operation: InvoiceOperation, response: &HttpResponse)` | `Result<ValidationResponse, ZatcaError>` |
| `ComplianceCsid::decode_response(env: Environment, response: &HttpResponse)` | `Result<ComplianceCsid, ZatcaError>` |
| `ProductionCsid::decode_response(env: Environment, response: &HttpResponse)` | `Result<ProductionCsid, ZatcaError>` |
| `RenewalOutcome::decode_response(env: Environment, response: &HttpResponse)` | `Result<RenewalOutcome, ZatcaError>` |

`InvoiceOperation` is `Reporting`, `Clearance`, `Compliance` or `StandardReporting`. It implements `Serialize` and
`Deserialize`, and more operations can be added. Make the `HttpResponse` [from what you stored](https://docs.fatoority.com/rust/reference/stored-responses/#incomplete-responses). These functions also work on `wasm32` targets. See [Reading a stored response](https://docs.fatoority.com/rust/reference/stored-responses/#stored-responses).
