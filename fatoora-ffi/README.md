# fatoora-ffi: ZATCA Phase 2 SDK for C and C++

fatoora-ffi is the C and C++ library of [fatoority](https://github.com/mqqz/fatoority), an open-source
project for Saudi e-invoicing (Fatoora). It builds, signs, checks and submits ZATCA invoices, and any
language that can call C functions can use it.

[Documentation](https://docs.fatoority.com/c/) · [Free ZATCA tools](https://fatoority.com/tools/) ·
[ZATCA errors explained](https://fatoority.com/errors/) · [Source](https://github.com/mqqz/fatoority) ·
[Changelog](https://github.com/mqqz/fatoority/blob/main/CHANGELOG.md)

- Standard and simplified invoices, credit notes, debit notes and prepayments, as UBL 2.1 XML
- VAT and totals, calculated with exact decimals
- Checks on your own machine: the UBL schema and all 257 business rules of ZATCA's SDK 238-R3.4.8
- Signatures, invoice hashes and QR codes, with the key in memory or in an HSM or KMS
- CSRs, and the compliance and production credentials (CSIDs) of a device
- Reporting and clearance, with the built-in client or your own

> fatoority is an independent project. It is not affiliated with or endorsed by ZATCA
> (Zakat, Tax and Customs Authority).

For these languages there is a ready package, so you do not need this crate:

| Language | Package |
| --- | --- |
| Rust | [`fatoora-core`](https://crates.io/crates/fatoora-core) |
| Python | [`fatoority` on PyPI](https://pypi.org/project/fatoority/) |
| JavaScript, TypeScript | [`fatoority` on npm](https://www.npmjs.com/package/fatoority) |
| C#, .NET | [`Fatoority` on NuGet](https://www.nuget.org/packages/Fatoority) |
| Kotlin, Java, Android | [`com.fatoority:fatoority` on Maven Central](https://central.sonatype.com/artifact/com.fatoority/fatoority) |
| Dart, Flutter | [`fatoority` on pub.dev](https://pub.dev/packages/fatoority) |
| Command line | [`fatoora-cli`](https://crates.io/crates/fatoora-cli) |

## Installation

Download the `fatoora-ffi-*` archive for your platform from
[GitHub Releases](https://github.com/mqqz/fatoority/releases) and extract it:

| Archive | Platform |
| --- | --- |
| `x86_64-unknown-linux-gnu` | Linux on x86-64. The 0.8.0 archive needs glibc 2.38 or later. On an older system, build from source. |
| `aarch64-apple-darwin` | macOS on Apple silicon |
| `x86_64-pc-windows-msvc` | Windows on x86-64, with the [Microsoft Visual C++ v14 x64 runtime](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist) |

| In the archive | Use |
| --- | --- |
| The shared library | Link to it, and put it next to your program |
| `include/fatoora.h` | The only header you include in C |
| `src/fatoora.c` | Compile this together with your C program |
| `include/diplomat-cpp/` | Headers for C++17. You do not need `fatoora.c` for these. |
| `examples/c/` | Small programs in C |

Always use the headers and the library of the same release. On Linux, in the extracted folder:

```sh
cc -std=c11 -Iinclude app.c src/fatoora.c -L. -lfatoora_ffi -Wl,-rpath,'$ORIGIN' -o app
c++ -std=c++17 -Iinclude/diplomat-cpp app.cpp -L. -lfatoora_ffi -Wl,-rpath,'$ORIGIN' -o app-cpp
```

On Windows, link `fatoora_ffi.dll.lib` and keep `fatoora_ffi.dll` next to your `.exe`. With CMake, the
[CMake guide](https://docs.fatoority.com/c/guides/cmake/) has a complete project.

## Quick start

This function builds a simplified invoice, signs it and runs the strict check: the schema, ZATCA's
rules, the signature, the QR code, the certificate and the invoice's place in the chain. Nothing is
sent. You need fatoority 0.9 or later. The [complete quickstart](https://docs.fatoority.com/c/) also reads the files, prints the
warnings and saves the XML.

```c
#include "fatoora.h"

#define TRY(call) do { status = (call); if (status != FATOORA_OK) goto cleanup; } while (0)

/* Pass a new UUID for every invoice, and the issue time in Riyadh, such as 2026-10-26T12:00:00.
   Free *xml with fatoora_string_free, and *error with fatoora_error_free. */
FatooraStatus issue_invoice(const FatooraInvoiceSigner *signer, const char *uuid,
                            const char *issued_at, char **xml, FatooraError **error) {
    FatooraStatus status = FATOORA_OK;
    FatooraChainPosition *position = NULL;
    FatooraInvoiceBuilder *builder = NULL;
    FatooraAddress *address = NULL;
    FatooraPaymentMeans *cash = NULL;
    FatooraFinalizedInvoice *invoice = NULL;
    FatooraSignedInvoice *signed_invoice = NULL;
    FatooraLocallyValidatedInvoice *validated = NULL;

    /* The device's first invoice. For the next one, use fatoora_chain_position_after. */
    TRY(fatoora_chain_position_first(&position, error));

    FatooraInvoiceOptions options = {.kind = FATOORA_TAX, .subtype = FATOORA_SIMPLIFIED};
    TRY(fatoora_invoice_builder_new(&options, &builder, error));
    TRY(fatoora_invoice_builder_set_id(builder, "INV-1001", error));
    TRY(fatoora_invoice_builder_set_uuid(builder, uuid, error));
    TRY(fatoora_invoice_builder_set_issue_datetime(builder, issued_at, error));
    TRY(fatoora_invoice_builder_set_currency(builder, "SAR", error));
    TRY(fatoora_invoice_builder_set_chain_position(builder, position, error));

    FatooraAddressOptions location = {
        .country_code = "SA", .city = "Riyadh", .street = "King Fahd Road",
        .building_number = "1234", .postal_code = "12222",
        .additional_number = "5678", .district = "Olaya"
    };
    TRY(fatoora_address_new(&location, &address, error));
    FatooraPartyOptions seller = {
        .name = "Example Store", .address = address, .vat_id = "399999999900003",
        .other_id = "7003339333", .scheme = "CRN"
    };
    TRY(fatoora_invoice_builder_set_seller(builder, &seller, error));
    TRY(fatoora_payment_means_new("10", NULL, &cash, error)); /* 10 = cash */
    TRY(fatoora_invoice_builder_add_payment_means(builder, cash, error));
    FatooraLineItemOptions item = {
        .description = "Notebook", .quantity = "2", .unit_code = "PCE",
        .unit_price = "50", .vat_rate = "15", .category = FATOORA_VAT_STANDARD
    };
    TRY(fatoora_invoice_builder_add_line_item(builder, &item, error));

    TRY(fatoora_invoice_builder_build(builder, &invoice, error));
    TRY(fatoora_invoice_signer_sign(signer, invoice, &signed_invoice, error));
    /* If a check fails, fatoora_error_details_json has every finding. */
    TRY(fatoora_signed_invoice_validate_for_issuance(signed_invoice, position, NULL, &validated, error));
    TRY(fatoora_signed_invoice_xml(signed_invoice, xml, error));
cleanup:
    fatoora_locally_validated_invoice_free(validated);
    fatoora_signed_invoice_free(signed_invoice);
    fatoora_finalized_invoice_free(invoice);
    fatoora_payment_means_free(cash);
    fatoora_address_free(address);
    fatoora_invoice_builder_free(builder);
    fatoora_chain_position_free(position);
    return status;
}
```

Create the signer once with `fatoora_invoice_signer_from_pem`, and reuse it.

## Submit to ZATCA

This reports a simplified invoice. For a standard invoice, call
`fatoora_zatca_client_clear_standard_invoice`, and give the buyer the XML that ZATCA returns.

```c
FatooraStatus report_invoice(const char *signed_xml, const char *token, const char *secret,
                             FatooraError **error) {
    FatooraStatus status = FATOORA_OK;
    FatooraConfig *config = NULL;
    FatooraZatcaClient *client = NULL;
    FatooraProductionCsid *credentials = NULL;
    FatooraSignedInvoice *invoice = NULL;
    FatooraValidationResponse *response = NULL;

    TRY(fatoora_config_new(FATOORA_NON_PRODUCTION, &config, error)); /* the sandbox */
    TRY(fatoora_zatca_client_new(config, &client, error));
    TRY(fatoora_production_csid_new(FATOORA_NON_PRODUCTION, NULL, token, secret, &credentials, error));
    TRY(fatoora_signed_invoice_from_xml(signed_xml, &invoice, error));
    TRY(fatoora_zatca_client_report_simplified_invoice(client, invoice, credentials, "en",
                                                       &response, error));
    /* HTTP success alone is not acceptance. */
    TRY(fatoora_validation_response_ensure_accepted(response, error));
cleanup:
    fatoora_validation_response_free(response);
    fatoora_signed_invoice_free(invoice);
    fatoora_production_csid_free(credentials);
    fatoora_zatca_client_free(client);
    fatoora_config_free(config);
    return status;
}
```

## Onboard a device

Create the private key and the certificate request (CSR) once per device. Start from the sample
[`csr.properties`](https://github.com/mqqz/fatoority/blob/main/docs/assets/examples/csr.properties). This
example is in C++, where the headers free every object for you:

```cpp
#include "fatoora/BindingError.hpp"
#include "fatoora/Csr.hpp"
#include "fatoora/CsrProperties.hpp"
#include "fatoora/Environment.hpp"
#include "fatoora/SigningKey.hpp"
#include <fstream>
#include <iostream>
#include <stdexcept>
#include <utility>

template <class T>
T check(diplomat::result<T, std::unique_ptr<fatoora::BindingError>> result) {
    if (!result.is_ok()) throw std::runtime_error(std::move(result).err().value()->message());
    return std::move(result).ok().value();
}

int main() try {
    auto properties = check(fatoora::CsrProperties::from_file("csr.properties"));
    auto key = check(fatoora::SigningKey::generate());
    auto csr = check(properties->build(*key, fatoora::Environment::NonProduction));
    std::ofstream("csr.pem") << check(csr->to_pem());
    std::ofstream("key.pem") << check(key->to_pem()); // Keep this file secret.
} catch (const std::exception &error) {
    std::cerr << error.what() << '\n';
    return 1;
}
```

Then send ZATCA the CSR and an OTP, the one-time password that you get in the Fatoora portal, with
`fatoora_zatca_client_request_compliance_csid`. Send your sample invoices with `fatoora_zatca_client_check_invoice_compliance`, and get the
final credentials with `fatoora_zatca_client_request_production_csid`. [API requests](https://docs.fatoority.com/c/guides/api/) has the code.

## Guides

| Goal | Guide |
| --- | --- |
| Add it to a CMake project | [CMake](https://docs.fatoority.com/c/guides/cmake/) |
| Use it from C++ | [C++ headers](https://docs.fatoority.com/c/reference/cpp/) |
| Follow one invoice from start to sandbox | [Sandbox walkthrough](https://docs.fatoority.com/c/guides/sandbox-walkthrough/) |
| Build invoices, credit notes, discounts and mixed VAT | [Invoice creation](https://docs.fatoority.com/c/guides/invoice-creation/), [recipes](https://docs.fatoority.com/c/guides/invoice-recipes/) |
| Sign with a PEM key, or with an HSM or cloud KMS | [Signing](https://docs.fatoority.com/c/guides/invoice-signing/), [external signing](https://docs.fatoority.com/c/guides/external-signing/) |
| Check invoices before you send them | [Validation](https://docs.fatoority.com/c/guides/validation/), [what it proves](https://docs.fatoority.com/c/concepts/validation/) |
| Create a CSR, get credentials, report and clear | [CSR](https://docs.fatoority.com/c/guides/csr/), [API requests](https://docs.fatoority.com/c/guides/api/) |
| Move to production and renew credentials | [Go live](https://docs.fatoority.com/c/guides/go-live/) |
| Fix common errors | [Troubleshooting](https://docs.fatoority.com/c/guides/troubleshooting/) |
| Look something up | [C reference](https://docs.fatoority.com/c/reference/package/) |

## Good to know

| Topic | What to know |
| --- | --- |
| Results | A function that can fail returns a `FatooraStatus` and writes its result through a pointer. Only read the result after `FATOORA_OK`. |
| Text | Input is UTF-8 and is not kept after the call. Free output with `fatoora_string_free`. The message and details of an error belong to the error. |
| Objects | Free each one once, with its own function, such as `fatoora_signed_invoice_free`. Building uses up the builder, and signing uses up the invoice, even when they fail, but you still free them. |
| Amounts | Text such as `"15.25"`, without an exponent or spaces. |
| Threads | Do not use an object in two threads if one of the calls changes it, uses it up or frees it. |
| C++ | Results are `diplomat::result`, objects are `std::unique_ptr`, and optional text is `std::optional<std::string>`. The names are those of the C functions, in the namespace `fatoora`. |
| Timeout | The API calls block. A request can take 60 seconds. Use `fatoora_zatca_client_with_timeout` for another limit. |
| No clear result | After a timeout or a server error, send the same signed XML again. Do not sign or build the invoice again. The library never repeats a request by itself. |
| Local checks | They cannot tell if ZATCA trusts your certificate or will accept the invoice. The signature and QR checks do not apply to standard invoices, because ZATCA adds its own stamp when it clears them. |

## Build from source

In a checkout of the [repository](https://github.com/mqqz/fatoority):

```sh
cargo build -p fatoora-ffi --release --locked
```

This writes the library to `target/release/`. Compile `bindings/c/fatoora.c` with your program, and use
`bindings/c` as the include folder for C or `bindings/cpp` for C++. Cargo does not generate these
headers again. After a change to the bridge, follow the
[Diplomat steps](https://docs.fatoority.com/development/diplomat/).

## Free tools and error lookup

These tools run in your browser, and nothing you paste is uploaded:

- [ZATCA XML validator](https://fatoority.com/tools/xml-validator/): the UBL schema and all 257 business rules
- [ZATCA QR code decoder](https://fatoority.com/tools/qr-decoder/): the seller, VAT number, totals, hash and signature
- [Invoice hash calculator](https://fatoority.com/tools/invoice-hash/): compare the hash with the one in the XML
- [All tools](https://fatoority.com/tools/): also sample invoices, an XML viewer, and CSR and certificate inspectors

Did ZATCA return an error such as `invalid-invoice-hash` or `BR-KSA-27`? Look it up in
[ZATCA errors explained](https://fatoority.com/errors/).

## Upgrading

Version 0.9 has breaking changes. Read [Upgrade from 0.8 to 0.9](https://docs.fatoority.com/c/upgrading/0.9/) first. Older guides: [0.8](https://docs.fatoority.com/c/upgrading/0.8/), [0.7](https://docs.fatoority.com/c/upgrading/0.7/), [0.6](https://docs.fatoority.com/c/upgrading/0.6/).

## License

The original code is licensed under the [MIT License](https://github.com/mqqz/fatoority/blob/main/LICENSE-MIT)
or the [Apache License, Version 2.0](https://github.com/mqqz/fatoority/blob/main/LICENSE-APACHE), at your
option. The library also contains the UBL schemas, and validation rules and messages from ZATCA's SDK,
which keep their own terms, including LGPL v3. Read
[THIRD_PARTY_NOTICES.md](https://github.com/mqqz/fatoority/blob/main/THIRD_PARTY_NOTICES.md) before you
distribute it.
