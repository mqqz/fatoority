---
title: When ZATCA Disables Clearance
description: What to do in {{ language }} when ZATCA has disabled clearance. Report the same signed standard invoice, try it in the sandbox, and see what is not confirmed.
languages: [python, javascript, csharp, kotlin, java, dart, rust, c]
---

# When clearance is disabled

{% set told = {
  "rust": ["`response.reporting_status()` is `Some(&ReportingStatus::Reported)`", "`response.clearance_status()` is `Some(&ClearanceStatus::Cleared)`"],
  "python": ["`response.reporting_status` is `ReportingStatus.REPORTED`", "`response.clearance_status` is `ClearanceStatus.CLEARED`"],
  "javascript": ["`response.reportingStatus` is `ReportingStatus.Reported`", "`response.clearanceStatus` is `ClearanceStatus.Cleared`"],
  "csharp": ["`response.ReportingStatus` is `ReportingStatus.Reported`", "`response.ClearanceStatus` is `ClearanceStatus.Cleared`"],
  "kotlin": ["`response.reportingStatus` is `ReportingStatus.Reported`", "`response.clearanceStatus` is `ClearanceStatus.Cleared`"],
  "java": ["`response.getReportingStatus()` is `ReportingStatus.Reported`", "`response.getClearanceStatus()` is `ClearanceStatus.Cleared`"],
  "dart": ["`response.reportingStatus` is `ReportingStatus.reported`", "`response.clearanceStatus` is `ClearanceStatus.cleared`"],
  "c": ["`fatoora_validation_response_reporting_status` gives `FATOORA_REPORTING_STATUS_REPORTED`", "`fatoora_validation_response_clearance_status` gives `FATOORA_CLEARANCE_STATUS_CLEARED`"],
}[slug] %}
**New in 0.9**{ .fy-new } ZATCA can disable clearance for a time, for example in an emergency. A standard invoice,
credit note or debit note is then reported instead of cleared.

## Clear or report { #clear-or-report }

{% set disabled_error = "`ZatcaError::ClearanceDisabled`" if slug == "rust" else "a `ClearanceDisabledError`" if slug in ("python", "javascript") else "an error for which `fatoora_error_is_clearance_disabled` is true" if slug == "c" else "a `ClearanceDisabledException`" %}
1. Ask for clearance, as always.
2. If you get {{ disabled_error }}, ZATCA has neither cleared nor reported the invoice. Go on only after this error. After a
   timeout, a server error or a broken response, ask for clearance again. For another redirect, [ask ZATCA](send-again.md#rare-cases).
3. Check your records for an earlier clearance request of this invoice that got no response. ZATCA may have cleared it
   then, and a report would make it cleared and reported. If there is one, ask ZATCA before you go on.
4. Pass **the same signed invoice** to `{{ "fatoora_zatca_client_" if slug == "c" }}{{ name("report_standard_invoice") }}`. Do not build or sign it again: both
   requests have the same document, with the same UUID, counter and hashes.
5. Store that the invoice was reported and not cleared.
6. Ask for clearance again with the next invoice. Only ZATCA's response tells you that clearance is back.

This code is for an invoice that was not sent before, so it leaves out step 3:

=== "Dart"

    ```dart
    --8<-- "bindings/dart/example/api.dart:clear-or-report"
    ```

=== "Other languages"

    {{ snippet("onboarding", "clear-or-report") }}

## After the report { #after-the-report }

| You get | What to do |
| --- | --- |
| **Accepted**{ .fy-accepted } | {{ told[0] }}. ZATCA sends back no stamp, QR code or invoice, so do not call `{{ "fatoora_validation_response_" if slug == "c" }}{{ name("match_cleared_invoice") }}`: it fails{% if slug != "rust" %} with the reason `not_clearance`{% endif %}. For a cleared invoice, {{ told[1] }}. |
| No response | ZATCA may have the invoice. Report the same signed invoice again, and do not go back to clearance. |
| HTTP 400, because the invoice is not a simplified document | Clearance is probably on again. Ask for clearance with the same signed invoice, unless an earlier report got no response: [ask ZATCA](send-again.md#rare-cases) then. |
| HTTP 409 | An error here, not a duplicate, because ZATCA describes it only for simplified invoices. The invoice may still be reported already, for example if you did not get the first response. Read the message, and do not make a new invoice. |

## Try it in the sandbox { #sandbox }

Clearance works in the sandbox, so create the client with the
[setting](api-client.md#client-settings) `{{ {"rust": "ZatcaClientBuilder::disable_sandbox_clearance", "python": "disable_sandbox_clearance=True", "csharp": "DisableSandboxClearance = true", "java": "disableSandboxClearance()", "kotlin": "disableSandboxClearance = true", "c": "fatoora_zatca_client_builder_disable_sandbox_clearance"}.get(slug, "disableSandboxClearance: true") }}`. Every clearance then gets this error, and the
sandbox accepts the report of the same signed invoice. You cannot create such a client for simulation or
production, nor with their address as its endpoint.

## How the library recognises it { #recognised }

An HTTP 303 alone does not prove that clearance is disabled, because a proxy can redirect too. The library also looks for
the English message of ZATCA's API documentation, so do not ask for Arabic messages when you clear. Any other 303 is an
ordinary {% if slug == "rust" %}`ZatcaError::Response`{% elif slug == "c" %}`FATOORA_API` error{% elif slug in ("python", "javascript") %}`ApiError`{% else %}`ApiException`{% endif %}.
{% if slug == "javascript" %}

A browser hides every 303, so there you only get a `NetworkError`. Send from a server.
{% endif %}

## What we could not confirm { #not-confirmed }

- **The message in simulation and production.** The library follows ZATCA's documents, and the sandbox responds as they
  say. ZATCA said in August 2025 that it had never disabled clearance, so nobody could check the others. If ZATCA uses
  another message there, you get the ordinary error. Read its text and ask ZATCA before you report the invoice.
- **Another status.** In June 2024 a developer got this message with HTTP 400, which is an ordinary error too. Nothing in
  the invoice is wrong then, so do not correct or replace it. Keep the response and ask ZATCA.
- **HTTP 400 for the report**, once clearance is on again. Developers have reported it, but ZATCA does not document it.
- **Arabic messages.** The sandbox uses English even if you ask for Arabic. We do not know what simulation and production do.
- **What to give the buyer** of a reported standard invoice. ZATCA's documents do not say. Ask ZATCA before you need it.

[What we found](https://docs.fatoority.com/development/clearance-disabled-evidence/) has all the sources.
