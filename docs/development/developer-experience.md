---
title: Developer experience audit for 0.9
description: What we found when we used fatoority like an application developer, which workflows are supported and tested, and what is worth changing before 1.0.
---

# Developer experience audit

Before 0.9 we wrote the programs of an application that issues invoices, with the public API and the guides only.
They are in [`interop/consumer`](https://github.com/mqqz/fatoority/tree/main/interop/consumer). It is a project of its own, outside the workspace,
and talks to a gateway on the same machine. It also builds the Rust examples of the guides and runs all but two. CI
runs it in the job `fresh-consumer`.

## Which workflows work

"Supported" means that the public API and the guides are enough. The last column says what nobody has confirmed with
ZATCA.

| Workflow | State | Seen with ZATCA | Unverified |
| --- | --- | --- | --- |
| Onboarding | Supported | Sandbox, by the live tests | Simulation and production. The final certificate in the sandbox does not fit your key, so signing with your own final certificate only ran against a test authority. |
| Simplified invoice: issue, check, report | Supported | Sandbox, by the live tests | Simulation and production |
| Lost answer, restart, same document again | Supported | No | The 409 for a repeated report rests on [ZATCA's announcement](clearance-disabled-evidence.md). The sandbox does not seem to look for duplicates. What happens after 24 hours is not known. |
| Clearance and the returned invoice | Supported | Sandbox, and one simulation answer that others published | An answer from production, and [the body of a 208](cleared-invoice-evidence.md#not-confirmed). Nobody can check that the stamp is ZATCA's. |
| Reporting while clearance is disabled | Supported as documented | Sandbox only | [Simulation and production](clearance-disabled-evidence.md#not-confirmed), and what to give the buyer |
| Rejections and corrections | Supported | No. The answers are made up in the shape of ZATCA's documentation. | What a business owes after a rejection, and when it needs a credit note, is not for the library to say |
| Renewal | Supported | Sandbox, which skips the checks | [The HTTP 428](renewal-evidence.md#not-confirmed) with provisional credentials, and whether [the counter restarts](chain-evidence.md#the-counter-after-a-renewal) |

### Tests in the other languages

C#, Kotlin, Java, C and the synchronous Python client send through the same Rust code as `interop/consumer`. Their tests
cover what is their own: types, errors, ownership and each call of these workflows. A copy of the whole set would test nothing new.
JavaScript, Dart and `AsyncZatcaClient` in Python send with the HTTP client of the language, so each of them has a test for the
workflow that depends on it most: a lost answer, a restart and the same document again.

The Rust examples of the guides now run against this checkout, in the workflow `rust`. A change only to the quickstart, the
Axum example (`docs/assets/examples/sdk/rust`) or the sandbox walkthrough (`docs/assets/examples/journey`) does not start
it, because those folders are not in its path filter. Such a change is checked with the next change to the Rust code,
or by hand with `cargo test --manifest-path interop/consumer/Cargo.toml`. The examples of the other languages only run
against the published packages, so the ones that need 0.9 are skipped until it is out.
`scripts/check_docs_examples.py` lists them.

## Changed because of this audit

| We stumbled over | Now |
| --- | --- |
| `accept_language` with `AR` or `ar-SA` gave English messages without a word | Both give Arabic, and an unknown language is an error |
| The CSR guide saves `csr.pem`, but nothing could read it again | `Csr::from_pem` in every language |
| With your own HTTP client, `retry_after` was lost, because `decode(status, body)` has no headers. Only Rust could make an `HttpResponse`. | Every language can, from the headers that its HTTP clients give |
| In C++17, an empty `{}` for the body of an answer aborted the program | It is an empty body, as in C++20 |
| `Debug` of an `InvoiceBuilder` printed the customer's invoice | It has the UUID only |
| Examples issued invoices after a check that does not look at the counter or the certificate, and copied the first previous hash by hand | They use the strict check and `ChainPosition` |
| The storage example kept an answer without asking whether all of it had arrived | It checks that first |
| Some examples expected `REPORTED` after `ensure_accepted`, but a duplicate passes too, with any status | They print the outcome |
| The guides told you to correct the invoice after every error from `ensure_accepted`, also for an unknown answer | They tell the two apart, and say when a correction, the next place in the chain or a credit note is right |
| "Never sign it again" came without the reason | The hash stays the same, so it does not show that your copy is no longer the document that ZATCA has |

## What an application still has to do itself

| | Where |
| --- | --- |
| Write JSON | The options of the ZATCA check in C#, Kotlin, Java and C. The body for ZATCA comes from the library. |
| Read JSON | The headers of a prepared request in JavaScript, C#, Kotlin, Java and C |
| Decode a certificate | Only with the command line, for a token from ZATCA |
| Parse XML | Only to read the data of a cleared invoice. UUID, hash and QR code are there. |
| Know HTTP statuses | To tell which failed requests to send again. See recommendation 5. |
| Copy ZATCA's codes | Payment means, units, VAT exemption reasons and the prepayment code `386` |
| Repeat validation rules | Nothing found |
| Convert types | The issue time to text in JavaScript, C#, Kotlin and Java |
| Handle ownership | Building uses up the builder, and signing the invoice. In Kotlin, Java, C# and C every object is closed by hand. |

## Recommendations

The maintainer approved all of them for 0.9.0 on 27 December 2026. They follow in separate changes, so the code under "Now" is
how it is until then. The first three change or remove something, and so does the last row of 6. The others only add.

### 1. Make `new` fail in JavaScript

42 classes have a static `create` or another factory. With `new` they write to the console and give an empty object that still works: the hash of an empty
`SignedInvoice` is `""`, and its JSON for ZATCA has three empty fields. Only TypeScript notices. This can put wrong data into a
database, and the change is small: `LocallyValidatedInvoice` already throws, and the generator can do the same for the others.

```javascript
const invoice = new SignedInvoice(xml);
// Now: a line in the console, and invoice.invoiceHash is ''
// Proposed: TypeError: SignedInvoice has no public constructor; use SignedInvoice.fromXml
```

### 2. Take the clearance mode out of the calls

Every call to report or clear needs a `ClearanceMode`, and only one value is right for each of them. The wrong one compiles
and is sent. Dart already chooses it for you, and `report_standard_invoice` does not have it.

```rust
// Now
client.report_simplified_invoice(&invoice, &credentials, ClearanceMode::Disabled, None).await?;
client.clear_standard_invoice(&invoice, &credentials, ClearanceMode::Enabled, None).await?;
// Proposed
client.report_simplified_invoice(&invoice, &credentials, None).await?;
client.clear_standard_invoice(&invoice, &credentials, None).await?;
```

One use remains: a clearance with the mode *disabled* is the only known way to see in the sandbox what ZATCA answers while clearance
is disabled. A setting of the client would be enough for that. This breaks every call in every language, but the compiler finds
them all, except in Python and JavaScript.

### 3. Give lists to C#, Kotlin and Java

They read every list by its length and index, and the index is a `nuint` or a `BigInteger`. Python, Dart and, for reports, JavaScript
have real lists. The exceptions for a failed strict check have one too.

```csharp
// Now
for (nuint i = 0; i < results.WarningLen; i++)
{
    using var warning = results.WarningMessage(i);
    Console.WriteLine(warning.Code);
}
// Proposed
foreach (var warning in results.Warnings)
    Console.WriteLine(warning.Code);
```

```kotlin
// Now
for (i in 0 until results.warningLen.toLong()) {
    results.warningMessage(BigInteger.valueOf(i)).use { println(it.code) }
}
// Proposed
results.warnings.forEach { println(it.code) }
```

The items should be plain values, as in Python and Dart, so that nobody has to close them. The lists can be added next to
the present members. Removing those is the breaking part.

### 4. Take the time and the options as types

```csharp
// Now
builder.SetIssueDatetime(DateTime.UtcNow.ToString("yyyy-MM-dd'T'HH:mm:ss'Z'", CultureInfo.InvariantCulture));
InvoiceBuilder.Create(InvoiceTypeKind.Tax, InvoiceSubType.Simplified, null, null, null, null);
Xml.ValidateZatca(xml, JsonSerializer.Serialize(new { previous_invoice_hash = hash }));
// Proposed
builder.SetIssueDatetime(DateTimeOffset.UtcNow);
InvoiceBuilder.Create(InvoiceTypeKind.Tax, InvoiceSubType.Simplified);
Xml.ValidateZatca(xml, previousInvoiceHash: hash);
```

The same goes for `Instant` or `OffsetDateTime` in Kotlin and Java, and for `Date` in JavaScript, where a time with milliseconds must
be cut by hand today. The strict check already takes these types.

### 5. Say when to send the same invoice again

`is_transient` is false for a successful answer that cannot be read, and for an unknown one, although the guide tells you to
send the same document again. An application that only looks at `is_transient` leaves such an invoice unsent.
[The test](https://github.com/mqqz/fatoority/blob/main/interop/consumer/tests/workflows/corrections.rs) needs this:

```rust
// Now
let send_again = match &result {
    Ok(response) => matches!(response.outcome(), InvoiceOutcome::Unknown),
    Err(ZatcaError::ResponseDecode { .. } | ZatcaError::ResponseEncoding(_)) => true,
    Err(error) => error.is_transient(),
};
// Proposed, on the error and on the response
let send_again = result.as_ref().map_or_else(|e| e.is_outcome_unknown(), |r| r.is_outcome_unknown());
```

The name and the exact cases need thought: a report of a standard invoice with HTTP 409 is also uncertain, but sending it again
does not help.

### 6. Smaller additions in Rust

| Now | Proposed |
| --- | --- |
| `invoice::xml::parse::parse_signed_invoice_xml(&xml)?`, found only by reading the docs | `SignedInvoice::from_xml(&xml)?`, as in every other language and next to `from_submission_json`. The same for `FinalizedInvoice`. |
| `warning.finding.code` on a `ZatcaFinding` | `warning.code()`, and the same for the message and the severity |
| `?` in `main` prints about 7,600 characters for an `IssuanceValidationError` with two findings, because its `Debug` has the whole report | `Debug` with the findings only |
| `kind.clone()` for an `InvoiceType` | `InvoiceType: Copy`. It only holds an `InvoiceSubType`, which is `Copy`. |
| `CsrError::DerEncode`, "failed DER encoding" with the kind `Crypto`, when `Csr::from_pem` or `from_der` cannot *read* a CSR. For the key next to it, the same mistake is `KeyDecode` with the kind `InvalidInput`. | A variant `CsrError::Decode` with the kind `InvalidInput`, for both functions. Then one `except InvalidInputError` covers both saved files, in every language. This one breaks a `match`. |

### 7. Credentials on the command line

The guide needs `jq`, `base64` and `fold` to make a certificate from ZATCA's answer:

```sh
# Now
{ echo '-----BEGIN CERTIFICATE-----'
  jq -r .binarySecurityToken credentials.json | base64 -d | fold -w 64
  echo; echo '-----END CERTIFICATE-----'; } > certificate.pem
# Proposed
fatoora cert-info --credentials credentials.json --pem > certificate.pem
```
