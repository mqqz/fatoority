# Fix common errors

Source: https://docs.fatoority.com/cli/guides/troubleshooting/

Search this page for the message you see.

## Install and setup

| You see | Do this |
| --- | --- |
| `command not found` | Add the folder with `fatoora` to your `PATH` and open a new terminal. |
| The input file is not found | Run the command from the file's folder, or give the full path. |

## Build and sign

| You see | Do this |
| --- | --- |
| `private key does not match signing certificate` | Use the key you created together with the CSR for this certificate. |
| `expected a CERTIFICATE PEM block, got PRIVATE KEY` | You swapped `--cert` and `--key`. For binary files, add `--cert-format der --key-format der`. |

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
| A timeout or a server error | Send the same signed XML again. Do not [sign or build it again](https://docs.fatoority.com/cli/guides/api/#read-the-result). |
| An error from ZATCA in `validationResults` | ZATCA responded, but did not accept the invoice. If the outcome is **Rejected**, read its messages, fix the data and issue a new invoice. |
| Status 400 | Only issue a new invoice if ZATCA says that it rejected this one. Otherwise see the rare cases below. |

**Rare cases: status 303 and some 400s**

Do not make a new invoice in any of these cases. Keep the response and read its message.

| You see | Do this |
| --- | --- |
| Status 303 on clearance | The invoice was not cleared. If ZATCA's message says that clearance is disabled, [report the same invoice](https://docs.fatoority.com/cli/guides/api/#clearance-disabled). The status alone does not prove it: another server can redirect too. Then ask ZATCA. |
| Status 400 on clearance with a message to use the other endpoint | Nothing in the invoice is wrong. Ask ZATCA. |
| Status 400 when you report a standard invoice, because it is not a simplified document | It was not reported, and clearance is probably on again. Ask for clearance with the same signed XML. If an earlier report of it got no response, ask ZATCA first. |
| Another status 400 without a clear rejection | Ask ZATCA if the message does not say what is wrong. |

## Still stuck?

If you think it is a bug, [open an issue](https://github.com/mqqz/fatoority/issues). Remove keys,
tokens and customer data first.
