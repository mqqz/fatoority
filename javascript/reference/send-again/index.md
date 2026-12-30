# Send again safely

Source: https://docs.fatoority.com/javascript/reference/send-again/

After a timeout or a server error, ZATCA may already have your invoice. **Send exactly the signed XML that you
stored**, and never a new copy. The library sends each request once, so when to send again is your decision.

## Ask the error

| Question | Ask | You get |
| --- | --- | --- |
| Did ZATCA respond? | `error.httpStatus` | The HTTP status, or `null` if no response came |
| Did the request leave at all? | `error.isUnsent` | True only if it certainly did not |
| Can the same request work later? | `error.isTransient` | True if the connection failed or broke, or for a timeout, HTTP 429 and HTTP 5xx |
| Can ZATCA have the invoice, and does sending it again tell me? | `error.shouldResendToConfirm` | True for the cases under [Not known](https://docs.fatoority.com/javascript/reference/send-again/#not-known) |

**Put the same signed XML back into the queue if one of the last two is true.** A response has the
last one too: `response.shouldResendToConfirm`. It is true if the outcome is unknown, except
for a compliance check, which neither reports nor clears anything:

```javascript
let sendAgain;
try {
  const response = await client.reportSimplifiedInvoice(invoice, credentials);
  sendAgain = response.shouldResendToConfirm;
} catch (error) {
  if (!(error instanceof FatooraError)) throw error;
  sendAgain = error.shouldResendToConfirm || error.isTransient;
}
```

If both are false, the outcome can still be open, as with HTTP 409 for a standard invoice. None of the four says that
ZATCA has the invoice. Only the outcome of a response does.

Ask only about errors of a request:

- Loading an invoice, a certificate or credentials gives errors that
say nothing about a request: they have no status and are not unsent. Keep that code out of the part that handles a failed request.
- Reading or matching a [cleared invoice](https://docs.fatoority.com/javascript/reference/cleared-invoices/) can fail after ZATCA accepted the invoice. Such an error
  has the HTTP status of the response, or none if you check the signature. The outcome of the response is what counts, so
  store the response first.

## What to do in each case

### ZATCA has it

| You have | What to do |
| --- | --- |
| A response with the outcome **Accepted** or **Duplicate** | Store the response, and the cleared XML if there is any. Do not send the invoice again. The only exception is a [missing cleared invoice](https://docs.fatoority.com/javascript/reference/cleared-invoices/#no-cleared-invoice). |

### ZATCA refused it

| You have | What to do |
| --- | --- |
| The outcome **Rejected**, from a response or from an error with HTTP 400 (`error.outcome`) | Correct it as [a new invoice](https://docs.fatoority.com/javascript/reference/send-again/#corrections), unless one of the two HTTP 400 messages in the [rare cases](https://docs.fatoority.com/javascript/reference/send-again/#rare-cases) fits |

### Not known: send the same XML again

In these cases ZATCA may have the invoice. Wait, then send the same signed XML:

| You have | Also |
| --- | --- |
| A network error without an HTTP status, such as a timeout | Nothing else |
| HTTP 429 or 5xx | Wait for `error.retryAfterMs` if it is there |
| A response with the outcome **Unknown** | If the second response is the same, look into it yourself |
| A network error with an HTTP status of 2xx: the response broke off or was too large | If it was too large, raise the [limit](https://docs.fatoority.com/javascript/reference/api-client/#client-settings) first |
| A successful status with a body that cannot be read | [Keep the response](https://docs.fatoority.com/javascript/reference/stored-responses/#send) |

### Fix something first

| You have | What to do |
| --- | --- |
| An unsent request | Nothing reached ZATCA. If the error is transient, send it later. If not, fix the settings, the credentials, the input or the kind of invoice. |
| HTTP 401 or 403 | ZATCA refused the credentials. Fix them, then send the same signed XML. Only 401 has [the kind](https://docs.fatoority.com/javascript/reference/errors/#kinds) for refused credentials; 403 is an ordinary API error with that status. |
| HTTP 303 when you clear, and the error says that clearance is disabled | [Report the same signed invoice](https://docs.fatoority.com/javascript/reference/clearance-disabled/) |
| HTTP 413 | The invoice is too large, and ZATCA did not receive it. Make it smaller, as a new invoice. |
| Any other HTTP 303, 400 or 409 | Do not make a new invoice yet. See the [rare cases](https://docs.fatoority.com/javascript/reference/send-again/#rare-cases). |
| Any other status | ZATCA or its gateway refused the request. Fix the cause first: see [Fix common errors](https://docs.fatoority.com/javascript/guides/troubleshooting/#send-to-zatca). |

**Rare cases: HTTP 303, 400 and 409 that do not settle it**

Do not make a new invoice in any of these cases. [Keep the response](https://docs.fatoority.com/javascript/reference/stored-responses/#send) and read its message.

| You have | What to do |
| --- | --- |
| HTTP 400 when you clear, and the message sends you to the other endpoint or says that the document has the wrong type | Nothing in the invoice is wrong. Ask ZATCA. |
| HTTP 400 when you [report a standard invoice](https://docs.fatoority.com/javascript/reference/clearance-disabled/), and the message says that it is not a simplified document | It was not reported, and clearance is probably on again. Ask for clearance with the same signed invoice. If an earlier report of it got no response, ask ZATCA first. |
| Any other HTTP 400 whose outcome is unknown, or that has none because the body cannot be read | ZATCA refused the request, but does not clearly say what it decided about the invoice. If the message does not say what is wrong, ask ZATCA. |
| HTTP 303 when you clear, without the message that clearance is disabled | Not cleared, and the status does not say why. Another server on the way can redirect too. Ask ZATCA. Do not report the invoice only because of this status. |
| HTTP 409 when you [report a standard invoice](https://docs.fatoority.com/javascript/reference/clearance-disabled/) | It may already be reported. Sending it again does not settle that. If the message does not say that the invoice was reported, ask ZATCA. |
| A network error with HTTP 303, 400 or 409: the response broke off or was too large | The message is lost, and with it what ZATCA decided. Send the same signed XML once more to get it, and go on with the case that fits. If the response was too large, raise the [limit](https://docs.fatoority.com/javascript/reference/api-client/#client-settings) first. For a simplified invoice with HTTP 409, the complete response is the duplicate: ZATCA has it. |

In JavaScript, a failed connection counts as "not known", because the HTTP client does not say whether it was
connected. The next step is the same. A browser hides the status of a redirect such as HTTP 303. There you get a network
error without a status that is not transient. The same request gives it again, so `shouldResendToConfirm` is false too.
## Why the same XML

ZATCA knows an invoice by its UUID and its [hash](https://docs.fatoority.com/javascript/reference/invoice-hash/). What you send again decides what it sees:

- Same bytes: a duplicate at worst.
- Signed again: same hash, but a different signature and QR code. ZATCA may then have another document than the one in
  your records or in the buyer's hands, and the hash does not show it.
- Built again with a new UUID or time: a new hash, so a second invoice.

**ZATCA only recognises a duplicate for 24 hours**, and says that it investigates repeated ones. If the first attempt
was longer ago, ask ZATCA what happened to the invoice before you send it again.

## What a queue needs

The code above decides about one attempt. A queue also needs:

- a limit on the attempts for one invoice, after which a person looks at it
- a pause between them: `error.retryAfterMs` if ZATCA gave one, and otherwise one that grows
- the time of the first attempt, because of the 24 hours
- the earlier attempts that got no response. One of them may have reached ZATCA, whatever a later attempt says. A refusal
  or [a disabled clearance](https://docs.fatoority.com/javascript/reference/clearance-disabled/) after such an attempt does not settle what happened to the invoice.

## Correct an invoice

| When it fails | Was it issued? | What to do |
| --- | --- | --- |
| Before you store and send it, in the [strict check](https://docs.fatoority.com/javascript/reference/invoice-validation/#issuance) for example | No | Fix the data. The next invoice takes the same place in the chain. |
| ZATCA refuses it | Yes | Keep it with ZATCA's response. Make a new invoice with a new UUID and time, in the [next place in the chain](https://docs.fatoority.com/javascript/reference/invoice-model/#chain-position). |
| ZATCA accepted it, and the sale changes later | Yes, and it stays valid | Issue a [credit or debit note](https://docs.fatoority.com/javascript/guides/invoice-recipes/#credit-note) that names it. |

**Make a new invoice only if the outcome is rejected.** The error from
`ensureAccepted` also comes for an unknown outcome, and an error with HTTP 400 can have an unknown
outcome or none. When the law asks for a note, and what else you owe after a refusal, is a question for ZATCA or
your tax adviser.

## Store it until you send it

Store the signed XML as soon as you have it, before you send anything. After a restart, read it and
send it. This needs credentials, but not the signing key, and ZATCA gets the exact bytes that you stored:

```javascript
const invoice = SignedInvoice.fromXml(storedXml);
const response = await client.reportSimplifiedInvoice(invoice, credentials);
```

Do not store prepared requests: they contain your credentials. The client only adds the credentials when it sends,
so a new secret needs no new invoice. It does not check whether the credentials belong to the certificate that
signed the invoice.

If another program sends your invoices, give it the
[JSON that ZATCA receives](https://docs.fatoority.com/javascript/reference/xml/#submission-json). It has no credentials either.

### Keep the file unchanged

Reading fails if the signature, the hash or the QR code does not match the content of the invoice. That
is not a check of the whole file. The [hash](https://docs.fatoority.com/javascript/reference/invoice-hash/) leaves some parts out, so
you get no error for other line endings, an added comment, or a change in the unsigned parts around the
signature. The changed file is then what ZATCA gets.

- Store the XML as UTF-8 bytes, and do not let anything convert the line endings.
- To notice every change, store your own SHA-256 of the file and compare it before you send.

## What we could not confirm

- What a standard invoice gets that you [report](https://docs.fatoority.com/javascript/reference/clearance-disabled/) a second time. HTTP 409 can mean that it was
  already reported.
- Whether ZATCA accepts an invoice that was signed before you [renewed](https://docs.fatoority.com/javascript/reference/credentials/#renewal). Send what is waiting
  before you renew.
