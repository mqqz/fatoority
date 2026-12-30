# Store and decode responses

Source: https://docs.fatoority.com/dart/reference/stored-responses/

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

Save this file, or [download it](https://github.com/mqqz/fatoority/blob/main/bindings/dart/example/recovery.dart):

```dart title="bin/main.dart"
// Keeps ZATCA's answer, so a restarted program can still read it.
import 'dart:convert';
import 'dart:io';

import 'package:fatoority/fatoority.dart';

final bodyFile = File('response.body');
final detailsFile = File('response.txt');

/// Keeps an answer, also one that broke off or is too large. A database row
/// with six columns works as well.
void store(InvoiceOperation operation, ZatcaHttpResponse response) {
  bodyFile.writeAsBytesSync(response.body);
  detailsFile.writeAsStringSync(
    '${operation.name} ${response.status} ${response.isComplete} '
    '${response.exceededLimit} ${response.retryAfter?.inSeconds}',
  );
}

/// Reads the answer again. This needs no client, invoice or credentials. An
/// incomplete answer throws the same kind of exception as before, and never
/// gives the outcome of the part that arrived.
ValidationResponse load() {
  final [operation, status, isComplete, exceededLimit, wait] = detailsFile
      .readAsStringSync()
      .split(' ');
  return ValidationResponse.decodeResponse(
    InvoiceOperation.values.byName(operation),
    ZatcaHttpResponse(
      status: int.parse(status),
      // An exception keeps how long the server asked you to wait. A missing
      // value was written as "null".
      headers: {if (wait != 'null') 'Retry-After': wait},
      body: bodyFile.readAsBytesSync(),
      isComplete: bool.parse(isComplete),
      exceededLimit: int.tryParse(exceededLimit),
    ),
  );
}

void main() {
  if (detailsFile.existsSync()) {
    final response = load();
    print('Outcome: ${response.outcome.name}');
    for (final message in response.validationResults.warnings) {
      print('Warning: ${message.code}');
    }
  } else {
    // `client.send(request)` gives you ZATCA's answer. We made this one up.
    final body = jsonEncode({
      'validationResults': {
        'status': 'WARNING',
        'warningMessages': [
          {'code': 'BR-KSA-98'},
        ],
      },
      'reportingStatus': 'REPORTED',
    });
    store(
      InvoiceOperation.reporting,
      ZatcaHttpResponse(status: 200, headers: {}, body: utf8.encode(body)),
    );
    print('Stored the answer. Run this again to read it.');
  }
}

```

Run it:

```sh
dart run bin/main.dart
```

You should see:

```text
Stored the answer. Run this again to read it.
```

Run it a second time to see the outcome.

Reading a stored response does not prove that it came from ZATCA. Protect your storage from changes.

## Keep the response before you decode it

`client.reportSimplifiedInvoice`
and the other calls only give you the decoded result. To get the response itself, prepare the request, send it and
decode the response in three steps. `store` is the function of the example above:

```dart
final request = client.prepareReportSimplifiedInvoice(invoice, credentials);
final response = await client.send(request);
store(request.operation!, response);
final result = request.decodeResponse(response);
request.dispose();
```

Sending gives you a response for **every** HTTP status, so you can also store a refusal. The error comes when
you decode it.

Sending gives you a response for **every** HTTP status, so you can also store a refusal. The error comes when
you decode it.

| On the response | Content |
| --- | --- |
| `status` | The HTTP status |
| `body` | The bytes of the body, unchanged. If the body is not complete, the part that arrived. |
| `isComplete` | Whether the whole body arrived. If you store a response that broke off, [store this too](https://docs.fatoority.com/dart/reference/stored-responses/#incomplete-responses). |
| `exceededLimit` | The limit in bytes, if the body was not read to the end because it is larger. Nothing for a complete body and for one that broke off. [Store this too](https://docs.fatoority.com/dart/reference/stored-responses/#incomplete-responses). |
| `headers` | All headers. If the gateway sends a request ID, it is here, and it helps when you ask ZATCA for support. |
| `retryAfter` | How long the server asks you to wait, from the `Retry-After` header, if it is there |

A request only goes to the address it was prepared for. A client with another endpoint refuses it.

## A response that broke off

A response without its whole body still has a status, and that can tell you what to do next. Store it too, with
the fact that it is not complete and the limit that it exceeded, and give both back when you decode it:

```dart
final response = ZatcaHttpResponse(
  status: status,
  headers: {if (retryAfterSeconds != null) 'Retry-After': '$retryAfterSeconds'},
  body: body,
  isComplete: isComplete,
  exceededLimit: exceededLimit,
);
final result = ValidationResponse.decodeResponse(operation, response);
```

An incomplete response is never accepted and never a duplicate. If the body matters, you get a `NetworkException`, of the type `api_response_read` or `api_response_too_large`. The same request
can get the whole body after the first, and gets the second again until you
[raise the limit](https://docs.fatoority.com/dart/reference/api-client/#client-settings). If the body does not matter, such as for HTTP 503, you get the error
of the status. The error [says whether to send the same signed XML again](https://docs.fatoority.com/dart/reference/send-again/).

## Responses with credentials

You can store the response to a request for credentials too. Instead of the operation, store two things that it does
not say:

| Store | Why |
| --- | --- |
| What you asked for: compliance credentials, production credentials or a renewal | Each has [its own function](https://docs.fatoority.com/dart/reference/stored-responses/#stored-response-functions) to read the response, and **more than one can read the same successful body**. The wrong one can give you compliance credentials as production ones, without an error. |
| The [environment](https://docs.fatoority.com/dart/reference/configuration/) | The credentials only work there. The prepared request has it. |

The other values are the same. Make the response from them [as above](https://docs.fatoority.com/dart/reference/stored-responses/#incomplete-responses), then use the function of
the request. Here for production credentials:

```dart
final credentials = ProductionCsid.decodeResponse(environment, response);
```

You get the same credentials or the same kind of error as from the prepared request. If part of a body with
credentials is missing, you get an error. For a request with an OTP the credentials are lost:
[ask again with a new OTP](https://docs.fatoority.com/dart/reference/credentials/#unclear-renewal). The exchange for production credentials has no OTP, so send the same
request again. If the body was above the limit, raise the limit first.

The body has the token and the secret, so **store it as carefully as a password**, also if it broke off.

## Your own HTTP code

To send requests with your own HTTP code,
prepare a request, send its method, address, headers and body unchanged, and decode the response:

- Decode failures too, and do not follow redirects.
- Do not log the headers: they contain your credentials.
- The endpoint is part of the address. The other [settings](https://docs.fatoority.com/dart/reference/api-client/#client-settings) do not apply: time limits, the
  size of the response and repeated requests are up to your code.
- Give the library the headers of the response too. Only they say how long to wait before you
  [send the invoice again](https://docs.fatoority.com/dart/reference/send-again/).
- If the response broke off, [say so](https://docs.fatoority.com/dart/reference/stored-responses/#incomplete-responses) when you make it.

```dart
// `reply` is a Response of package:http.
final response = ZatcaHttpResponse(
  status: reply.statusCode,
  headers: reply.headers,
  body: reply.bodyBytes,
);
final result = request.decodeResponse(response);
```

## Prepared requests

Each HTTP method has a `prepare` counterpart with the same inputs, such as
`prepareReportSimplifiedInvoice`. It returns a `PreparedRequest<T>` without sending
anything. `client.send(request)` gives you [the response as it came](https://docs.fatoority.com/dart/reference/stored-responses/#send), a `ZatcaHttpResponse`, and
`request.decodeResponse(response)` decodes it. To use your own HTTP code, send its `method`, `url` (`Uri`), `headers` (`Map<String, String>`) and `body`
(`Uint8List`) unchanged, then decode a
[`ZatcaHttpResponse` of your own](https://docs.fatoority.com/dart/reference/stored-responses/#http-failures-and-custom-transport).
You get what the HTTP method returns. `decode(status, body)` of 0.8 is deprecated. `environment` is the environment of the request, and
`operation` the `InvoiceOperation`, or `null` for a request for credentials.
Pass non-2xx responses through decoding too, and disable redirects. Do not log the
headers: they contain credentials. Call `dispose()` afterwards.

## Functions for stored responses

| Constructor | Creates |
| --- | --- |
| `ValidationResponse.decodeResponse(operation, response)` | `ValidationResponse` |
| `ComplianceCsid.decodeResponse(environment, response)` | `ComplianceCsid` |
| `ProductionCsid.decodeResponse(environment, response)` | `ProductionCsid` |
| `RenewalOutcome.decodeResponse(environment, response)` | `RenewalOutcome` |

`operation` is `InvoiceOperation.reporting`, `clearance`, `compliance` or `standardReporting`, `environment` is an
`Environment`, and `response` is a `ZatcaHttpResponse` that you make [from what you stored](https://docs.fatoority.com/dart/reference/stored-responses/#incomplete-responses). They throw the same exceptions as
the client. See [Reading a stored response](https://docs.fatoority.com/dart/reference/stored-responses/#stored-responses).
