---
title: "Fix ZATCA E-Invoicing Errors{{ in_language }}"
description: Causes and fixes for the errors you meet most often when you build, sign, validate and send Saudi e-invoices with {{ language }}.
---

# Fix common errors

Search this page for the message you see.

## Install and setup

=== "Python"

    | You see | Do this |
    | --- | --- |
    | `No module named 'fatoority'` | `import fatoora`. The package and the import have different names. |
    | `No matching distribution found for fatoority` | Use Python 3.10 to 3.14 on Linux x86-64, Windows x64 or an Apple Silicon Mac. Python 3.14 needs fatoority 0.9. Alpine, Linux on arm64 and Intel Macs have no package. In Docker on a Mac, add `--platform linux/amd64`. |

=== "JavaScript"

    | You see | Do this |
    | --- | --- |
    | `Cannot use import statement outside a module` | Run `npm pkg set type=module`, or name the file `.mjs`. |
    | `ERR_REQUIRE_ASYNC_MODULE` | Load the package with `await import('fatoority')`. In TypeScript, also set `"module": "nodenext"`; see [NestJS](nestjs.md). |
    | `EBADENGINE Unsupported engine` | Upgrade to Node.js 22 or later. |
    | `fatoora_ffi.wasm` gives 404 in a browser | Your bundler did not copy the file. Serve it next to the package's modules; see [the package reference](../reference/package.md). |
    | `The "src" argument must be of type string. Received type number` | Pass amounts as text: `'2.5'`, not `2.5`. |

=== "C#"

    | You see | Do this |
    | --- | --- |
    | `The type or namespace name 'Fatoority' could not be found` | `using Fatoora;`. The package and the namespace have different names. |
    | `'Environment' does not contain a definition for 'NonProduction'` | Use `ZatcaEnvironment`. `Environment` is a .NET class. |
    | `DllNotFoundException` on another system | Run on Linux x64 (not Alpine), Windows x64 or an Apple Silicon Mac. In Docker, use a Debian image such as `mcr.microsoft.com/dotnet/aspnet:8.0`. |
    | `DllNotFoundException` or `VCRUNTIME140.dll` on Windows | Install the [Visual C++ runtime](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist). |
    | `ObjectDisposedException` | You used an object after its `using` block. Copy the values you need first. |

=== "Kotlin, Java"

    | You see | Do this |
    | --- | --- |
    | `minSdkVersion ... cannot be smaller than version 26` | Set `minSdk = 26`. |
    | `Duplicate class com.fatoora...` | Use `fatoority-android` in Android modules and `fatoority` elsewhere, never both. |
    | `UnsatisfiedLinkError` on Android | Use an `arm64-v8a` device or an `x86_64` emulator. 32-bit devices are not supported. |
    | `UnsatisfiedLinkError` or `VCRUNTIME140.dll` on Windows | Install the [Visual C++ runtime](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist). |
    | "Application Not Responding" on Android | Move the work off the main thread; see [Android](android.md). |
    | `IllegalStateException` on a later call | You used an object after closing it. Copy the values you need first. |

=== "Dart"

    | You see | Do this |
    | --- | --- |
    | `version solving failed` | Run `flutter upgrade`. You need Flutter 3.38.1 or Dart 3.10. |
    | The app does not compile for Chrome | Flutter Web is not supported. |
    | `Unable to load asset: "assets/certificate.pem"` | Add the file to `pubspec.yaml` and restart the app. |
    | `VCRUNTIME140.dll was not found` on Windows | Ship the [Visual C++ runtime](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist) with your installer. |
    | The screen stutters while validating | Use `Xml.validateZatcaAsync`. |
    | `StateError` | Building uses up the builder, signing uses up the invoice, and `dispose()` ends any object. Read what you need first. |

=== "Rust"

    | You see | Do this |
    | --- | --- |
    | `the trait bound ... From<Uuid> is not satisfied` | Add the feature: `cargo add fatoora-core --features uuid`. |
    | `the trait bound ... From<DateTime<Utc>> is not satisfied` | Convert the time [through `SystemTime`](../reference/package.md#dates-and-times). |
    | `use of moved value` after signing or building | `build` uses up the builder and `sign` uses up the invoice. Read what you need first. |
    | `there is no reactor running` | The API client is `async`. Run it inside Tokio. |

=== "C"

    | You see | Do this |
    | --- | --- |
    | `undefined reference to fatoora_...` | Compile `src/fatoora.c` together with your program, and link `-lfatoora_ffi`. |
    | `error while loading shared libraries: libfatoora_ffi` | Add `-Wl,-rpath,'$ORIGIN'` and keep the library next to your program, or install it where the loader looks. |
    | `VCRUNTIME140.dll was not found` on Windows | Ship the [Visual C++ runtime](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist) with your installer. |
    | A crash in a function you call after freeing | Free each object once, after its last use. |

=== "CLI"

    | You see | Do this |
    | --- | --- |
    | `command not found` | Add the folder with `fatoora` to your `PATH` and open a new terminal. |
    | The input file is not found | Run the command from the file's folder, or give the full path. |

## Build and sign

{% if slug != "cli" %}
| You see | Do this |
| --- | --- |
| `invoice validation failed; Seller: Missing` | You did not set a required field. The message names each one. |
{% if slug not in ("rust", "dart") %}
| `invoice has been consumed` | Signing uses up the invoice. Read from the signed invoice instead. |
{% endif %}
{% if slug == "python" %}
| `issue_datetime must be timezone-aware` | Use `datetime.now(timezone.utc)`. |
| `decimal values must be Decimal, str, or int` | Pass `"2.5"`, not `2.5`. |
{% endif %}
{% if slug not in ("rust", "c") %}
| `text must not contain NUL` | Some text, often from an old database, has a zero character in it. Remove it first. |
{% endif %}
{% set broken_text = {"csharp": "EncoderFallbackException", "kotlin": "MalformedInputException", "java": "MalformedInputException", "dart": "Text contains an unpaired UTF-16 surrogate"} %}
{% if slug in broken_text %}
| `{{ broken_text[slug] }}` | Some text has half of an emoji or other long character, often because it was cut to a length. Cut it between characters. |
{% endif %}
| `private key does not match signing certificate` | Use the key you created together with the CSR for this certificate. A newer key does not fit an older certificate. |
| `expected a CERTIFICATE PEM block, got PRIVATE KEY` | You swapped the certificate and the key. |
{% else %}
| You see | Do this |
| --- | --- |
| `private key does not match signing certificate` | Use the key you created together with the CSR for this certificate. |
| `expected a CERTIFICATE PEM block, got PRIVATE KEY` | You swapped `--cert` and `--key`. For binary files, add `--cert-format der --key-format der`. |
{% endif %}

## Validate

| You see | Do this |
| --- | --- |
| Not valid, but no errors | Pass the previous invoice's hash. Without it, one check cannot run. |
| `PIH_MISMATCH` | The previous hash inside the invoice differs from the one you passed. Often a database write was lost. Save the hash and the invoice in one transaction. |
| `SIGNATURE_DIGEST` | The XML changed after signing. Store and send exactly the text you got, without formatting it. |
| `BR-KSA-98` (a warning) | The invoice is more than 24 hours old. Report simplified invoices within 24 hours. |
| Another `BR-...` code | A business rule found a problem in the invoice data. The message says which field. [ZATCA errors explained](https://fatoority.com/errors/) has a page for each code. |

## Send to ZATCA

| You see | Do this |
| --- | --- |
| Status 401 | The token, the secret and the environment must belong together. Sandbox credentials work in the sandbox only. |
| A timeout or a server error | Send the same signed XML again. Do not [sign or build it again](api.md#read-the-result). {% if slug != "cli" %}`{{ "fatoora_error_" if slug == "c" }}{{ name("should_resend_to_confirm") }}` on the error [covers every such case](../reference/send-again.md). {% endif %}|
| An error from {{ "ZATCA in `validationResults`" if slug == "cli" else "`" ~ name("ensure_accepted") ~ "`" }} | ZATCA responded, but did not accept the invoice. If the outcome is **Rejected**{ .fy-rejected }, read its messages, fix the data and issue a new invoice. {% if slug != "cli" %}If it is **Unknown**{ .fy-unknown }, do not: [send the same signed XML again](../reference/send-again.md). {% endif %}|
| Status 400 | Only issue a new invoice if ZATCA says that it rejected this one{% if slug != "cli" %}, which is the [outcome](../reference/api-client.md#interpret-an-invoice-response) of the error{% endif %}. Otherwise see the rare cases below. |
{% if slug not in ("cli", "javascript") %}
| `FATOORA_ZATCA_BASE_URL is set but no longer used` | [Set the endpoint](../reference/api-client.md#endpoint) in your code, or unset the variable. |
{% endif %}
{% if slug == "dart" %}
| Network errors only in an Android **release** build | Add the `INTERNET` permission to the main manifest. |
{% endif %}
{% if slug in ("kotlin", "java") %}
| Network errors only behind a company or debugging proxy | The client ignores certificates installed on the device or machine. Use [prepared requests](../reference/package.md#prepared-requests) with your own HTTP client. |
{% endif %}
{% if slug == "dart" %}
| Network errors only in a macOS app | Add the `com.apple.security.network.client` entitlement. |
{% endif %}

??? note "Rare cases: status 303 and some 400s"

    Do not make a new invoice in any of these cases. Keep the response and read its message.

    | You see | Do this |
    | --- | --- |
    | Status 303 on clearance | The invoice was not cleared. If ZATCA's message says that clearance is disabled, [report the same invoice](api.md#clearance-disabled). The status alone does not prove it: another server can redirect too. Then ask ZATCA. |
    | Status 400 on clearance with a message to use the other endpoint | Nothing in the invoice is wrong. Ask ZATCA. |
    | Status 400 when you report a standard invoice, because it is not a simplified document | It was not reported, and clearance is probably on again. Ask for clearance with the same signed XML. If an earlier report of it got no response, ask ZATCA first. |
    | Another status 400 without a clear rejection | Ask ZATCA if the message does not say what is wrong. |

## Still stuck?

{% if exists("reference/errors.md") %}
[Errors](../reference/errors.md) explains how to read the code and details of an error in your program.
{% endif %}
If you think it is a bug, [open an issue]({{ repo }}/issues). Remove keys,
tokens and customer data first.
