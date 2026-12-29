---
title: "Go Live with ZATCA E-Invoicing{{ in_language }}"
description: A short checklist for moving a {{ language }} integration from the ZATCA sandbox to production.
---

# Go live

Your integration works in the sandbox. Go through this list before you issue
real invoices.

## 1. Rehearse in simulation

Simulation behaves like production but has no legal effect. Register a device
there, and send every kind of invoice you plan to issue.

=== "CLI"

    Create the CSR with `--env simulation`, and replace `developer-portal` with
    `simulation` in the API address.

=== "Other languages"

    Use {{ api("Environment.SIMULATION", csharp="ZatcaEnvironment.Simulation", javascript="Environment.Simulation", kotlin="Environment.Simulation", java="Environment.Simulation", rust="Environment::Simulation", dart="Environment.simulation", c="FATOORA_SIMULATION") }}
    everywhere: for the CSR, the client and the credentials.

## 2. Register every device

Each till, server or branch that issues invoices is its own device. Each one needs
its own key, CSR, certificate, token and secret. [Get credentials](api.md#get-credentials)
for each of them in production; sandbox and simulation credentials do not work there.

=== "CLI"

    Create the CSR with `--env production`, and use `core` in the API address.

=== "Other languages"

    Use {{ api("Environment.PRODUCTION", csharp="ZatcaEnvironment.Production", javascript="Environment.Production", kotlin="Environment.Production", java="Environment.Production", rust="Environment::Production", dart="Environment.production", c="FATOORA_PRODUCTION") }}.

## 3. Keep the invoice chain safe

Store these in **one database transaction** for every invoice:

- the counter, which goes up by one
- the invoice hash, which goes into the next invoice
- the signed XML, exactly as it is

Lock the device's row while you do it, so two sales cannot get the same number.
Move on to the next invoice even if ZATCA has not responded yet: the chain follows
what you issued, not what ZATCA accepted.

{% if slug != "cli" %}
**New in 0.9**{ .fy-new } A [chain position](../reference/invoice-model.md#chain-position) gives you the next counter and
previous hash from the stored ones. It does not store or lock anything itself.

**New in 0.9**{ .fy-new } Before you store a signed invoice, run the [strict check](../reference/invoice-validation.md#issuance)
against that position. An invoice that fails was never issued, so the next one can take its place. An
invoice that ZATCA refuses was issued and [keeps its place](../reference/send-again.md#corrections).
{% endif %}

## 4. Protect the private key

Load it from a secret manager and never put it in your code or your app.
Better still, [keep it in an HSM or KMS](external-signing.md).

## 5. Send reliably

- Put the signed XML in a queue{% if slug != "cli" %}, [read it again](../reference/send-again.md#store-and-send) to send it{% endif %}, and report simplified ones **within 24 hours**.
- After a timeout or server error, send the same XML again{% if slug != "cli" %}, and [never a new copy](../reference/send-again.md#send-the-same-xml){% else %}. Do not sign it again: the hash would stay the same, but
  you would no longer have the document that ZATCA may have received{% endif %}.
- Give buyers of standard invoices the version ZATCA returned.
- Store every response{% if slug != "cli" %}, so that you can [read it again](../reference/stored-responses.md) after a restart{% endif %}. Send yourself an alert for rejections and for a queue that grows.

See [what each result means](api.md#read-the-result).

## 6. Plan the renewal

<span id="chain-after-renewal"></span>
Production certificates expire. Put the date in your calendar or monitoring now, and rehearse
[a renewal](renewal.md) in simulation. Ask ZATCA whether the invoice counter restarts then, because
[its own sources disagree](renewal.md#chain-after-renewal).

=== "CLI"

    `fatoora cert-info --cert certificate.pem` shows the date.

=== "Other languages"

    {{ api("Certificate.not_after", java="Certificate.getNotAfter") }} gives you the date. The
    certificate is [in your credentials](api.md#use-the-certificate).

## Requirements from ZATCA

These steps cover the software. For the legal requirements, read ZATCA's
[developer pages](https://zatca.gov.sa/en/E-Invoicing/SystemsDevelopers/Pages/default.aspx) and
[technical guidelines](https://www.zatca.gov.sa/ar/E-Invoicing/Introduction/Guidelines/Documents/E-invoicing%20Detailed%20Technical%20Guidelines.pdf).
