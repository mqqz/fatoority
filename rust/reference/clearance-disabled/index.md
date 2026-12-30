# When clearance is disabled

Source: https://docs.fatoority.com/rust/reference/clearance-disabled/

**New in 0.9** ZATCA can disable clearance for a time, for example in an emergency. A standard invoice,
credit note or debit note is then reported instead of cleared.

## Clear or report

1. Ask for clearance, as always.
2. If you get `ZatcaError::ClearanceDisabled`, ZATCA has neither cleared nor reported the invoice. Go on only after this error. After a
   timeout, a server error or a broken response, ask for clearance again. For another redirect, [ask ZATCA](https://docs.fatoority.com/rust/reference/send-again/#rare-cases).
3. Check your records for an earlier clearance request of this invoice that got no response. ZATCA may have cleared it
   then, and a report would make it cleared and reported. If there is one, ask ZATCA before you go on.
4. Pass **the same signed invoice** to `report_standard_invoice`. Do not build or sign it again: both
   requests have the same document, with the same UUID, counter and hashes.
5. Store that the invoice was reported and not cleared.
6. Ask for clearance again with the next invoice. Only ZATCA's response tells you that clearance is back.

This code is for an invoice that was not sent before, so it leaves out step 3:

```rust
/// Clears a standard invoice, or reports the same one if ZATCA says that
/// clearance is disabled.
pub async fn clear_or_report(
    client: &ZatcaClient,
    invoice: &SignedInvoice,
    credentials: &ProductionCsid,
) -> Result<ValidationResponse, ZatcaError> {
    let cleared =
        client.clear_standard_invoice(invoice, credentials, Some("en")).await;
    let response = match cleared {
        Err(ZatcaError::ClearanceDisabled(_)) => {
            client
                .report_standard_invoice(invoice, credentials, Some("en"))
                .await?
        }
        result => result?,
    };
    response.ensure_accepted()?;
    Ok(response)
}
```

## After the report

| You get | What to do |
| --- | --- |
| **Accepted** | `response.reporting_status()` is `Some(&ReportingStatus::Reported)`. ZATCA sends back no stamp, QR code or invoice, so do not call `match_cleared_invoice`: it fails. For a cleared invoice, `response.clearance_status()` is `Some(&ClearanceStatus::Cleared)`. |
| No response | ZATCA may have the invoice. Report the same signed invoice again, and do not go back to clearance. |
| HTTP 400, because the invoice is not a simplified document | Clearance is probably on again. Ask for clearance with the same signed invoice, unless an earlier report got no response: [ask ZATCA](https://docs.fatoority.com/rust/reference/send-again/#rare-cases) then. |
| HTTP 409 | An error here, not a duplicate, because ZATCA describes it only for simplified invoices. The invoice may still be reported already, for example if you did not get the first response. Read the message, and do not make a new invoice. |

## Try it in the sandbox

Clearance works in the sandbox, so create the client with the
[setting](https://docs.fatoority.com/rust/reference/api-client/#client-settings) `ZatcaClientBuilder::disable_sandbox_clearance`. Every clearance then gets this error, and the
sandbox accepts the report of the same signed invoice. You cannot create such a client for simulation or
production, nor with their address as its endpoint.

## How the library recognises it

An HTTP 303 alone does not prove that clearance is disabled, because a proxy can redirect too. The library also looks for
the English message of ZATCA's API documentation, so do not ask for Arabic messages when you clear. Any other 303 is an
ordinary `ZatcaError::Response`.

## What we could not confirm

- **The message in simulation and production.** The library follows ZATCA's documents, and the sandbox responds as they
  say. ZATCA said in August 2025 that it had never disabled clearance, so nobody could check the others. If ZATCA uses
  another message there, you get the ordinary error. Read its text and ask ZATCA before you report the invoice.
- **Another status.** In June 2024 a developer got this message with HTTP 400, which is an ordinary error too. Nothing in
  the invoice is wrong then, so do not correct or replace it. Keep the response and ask ZATCA.
- **HTTP 400 for the report**, once clearance is on again. Developers have reported it, but ZATCA does not document it.
- **Arabic messages.** The sandbox uses English even if you ask for Arabic. We do not know what simulation and production do.
- **What to give the buyer** of a reported standard invoice. ZATCA's documents do not say. Ask ZATCA before you need it.

[What we found](https://docs.fatoority.com/development/clearance-disabled-evidence/) has all the sources.
