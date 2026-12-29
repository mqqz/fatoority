---
title: How Saudi E-Invoicing Works
description: The ideas behind ZATCA Phase 2 in plain words - devices, CSRs, CSIDs, the invoice chain, and the difference between reporting and clearance.
canonical: python
---

# How e-invoicing works

You can build and sign invoices without knowing any of this. Read it before you
connect to ZATCA.

## Your system is a "device"

ZATCA registers each system that issues invoices: a till, a branch server, a web
backend. It calls one an *EGS unit*. Each device has its own private key, its own
certificate and its own sequence of invoices.

## A device gets credentials once

```mermaid
flowchart LR
    A[Key and CSR] --> B[Compliance credentials]
    B --> C[Send test invoices]
    C --> D[Production credentials]
```

1. The device creates a private key and a certificate request (**CSR**).
2. You enter a one-time password (**OTP**) from the Fatoora portal and send the
   CSR. ZATCA returns temporary *compliance* credentials.
3. You send sample invoices with them, so ZATCA can check your output.
4. ZATCA returns *production* credentials: a certificate, a token and a secret.

ZATCA calls these credentials a **CSID**. They expire, so plan to renew them.
A renewal goes through the same steps, with a new key and certificate request.

## Two kinds of invoice, two ways to send

| | Simplified (B2C) | Standard (B2B) |
| --- | --- | --- |
| Example | A shop receipt | An invoice to a company |
| You sign it | Yes | Yes, then ZATCA adds its own stamp |
| You send it | Within 24 hours (**reporting**) | Before the buyer gets it (**clearance**) |
| The buyer gets | Your signed invoice | The invoice ZATCA sends back |

Credit and debit notes follow the same split.

## Invoices form a chain

Every invoice from a device carries a counter that goes up by one, and the hash of
the invoice before it. A missing or edited invoice breaks the chain. All documents of
the device share it: standard and simplified invoices, credit notes and debit notes.

The first invoice has the counter 1. It has no predecessor, so it uses a fixed value as the
previous hash.

An invoice that ZATCA rejects keeps its place. Do not use its counter again: fix the
problem in a new invoice, which follows the last one you issued.

{% if slug != "cli" %}
A [chain position](../reference/invoice-model.md#chain-position) works out both values. Your
application stores the counter and hash of the last invoice; the library cannot know them.
{% else %}
Your application stores both values; the library cannot know them.
{% endif %}

## Three environments

| Environment | Use it for |
| --- | --- |
| Non-production (sandbox) | Development |
| Simulation | A full rehearsal with your real organization |
| Production | Live invoices |

Credentials belong to the environment that issued them. "Production credentials"
is the name of the second set above, and the sandbox issues them too.

{% if exists("guides/sandbox-walkthrough.md") %}
Next: [send your first sandbox invoice](../guides/sandbox-walkthrough.md).
{% else %}
Next: [create a CSR](../guides/csr.md).
{% endif %}
