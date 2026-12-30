# Fix common errors

Source: https://docs.fatoority.com/python/guides/troubleshooting/

Search this page for the message you see.

## Install and setup

| You see | Do this |
| --- | --- |
| `No module named 'fatoority'` | `import fatoora`. The package and the import have different names. |
| `No matching distribution found for fatoority` | Use Python 3.10 to 3.14 on Linux x86-64, Windows x64 or an Apple Silicon Mac. Python 3.14 needs fatoority 0.9. Alpine, Linux on arm64 and Intel Macs have no package. In Docker on a Mac, add `--platform linux/amd64`. |

## Build and sign

| You see | Do this |
| --- | --- |
| `invoice validation failed; Seller: Missing` | You did not set a required field. The message names each one. |
| `invoice has been consumed` | Signing uses up the invoice. Read from the signed invoice instead. |
| `issue_datetime must be timezone-aware` | Use `datetime.now(timezone.utc)`. |
| `decimal values must be Decimal, str, or int` | Pass `"2.5"`, not `2.5`. |
| `text must not contain NUL` | Some text, often from an old database, has a zero character in it. Remove it first. |
| `private key does not match signing certificate` | Use the key you created together with the CSR for this certificate. A newer key does not fit an older certificate. |
| `expected a CERTIFICATE PEM block, got PRIVATE KEY` | You swapped the certificate and the key. |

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
| A timeout or a server error | Send the same signed XML again. Do not [sign or build it again](https://docs.fatoority.com/python/guides/api/#read-the-result). `should_resend_to_confirm` on the error [covers every such case](https://docs.fatoority.com/python/reference/send-again/). |
| An error from `ensure_accepted` | ZATCA responded, but did not accept the invoice. If the outcome is **Rejected**, read its messages, fix the data and issue a new invoice. If it is **Unknown**, do not: [send the same signed XML again](https://docs.fatoority.com/python/reference/send-again/). |
| Status 400 | Only issue a new invoice if ZATCA says that it rejected this one, which is the [outcome](https://docs.fatoority.com/python/reference/api-client/#interpret-an-invoice-response) of the error. Otherwise see the rare cases below. |
| `FATOORA_ZATCA_BASE_URL is set but no longer used` | [Set the endpoint](https://docs.fatoority.com/python/reference/api-client/#endpoint) in your code, or unset the variable. |

**Rare cases: status 303 and some 400s**

Do not make a new invoice in any of these cases. Keep the response and read its message.

| You see | Do this |
| --- | --- |
| Status 303 on clearance | The invoice was not cleared. If ZATCA's message says that clearance is disabled, [report the same invoice](https://docs.fatoority.com/python/guides/api/#clearance-disabled). The status alone does not prove it: another server can redirect too. Then ask ZATCA. |
| Status 400 on clearance with a message to use the other endpoint | Nothing in the invoice is wrong. Ask ZATCA. |
| Status 400 when you report a standard invoice, because it is not a simplified document | It was not reported, and clearance is probably on again. Ask for clearance with the same signed XML. If an earlier report of it got no response, ask ZATCA first. |
| Another status 400 without a clear rejection | Ask ZATCA if the message does not say what is wrong. |

## Still stuck?

[Errors](https://docs.fatoority.com/python/reference/errors/) explains how to read the code and details of an error in your program.
If you think it is a bug, [open an issue](https://github.com/mqqz/fatoority/issues). Remove keys,
tokens and customer data first.
