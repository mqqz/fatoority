---
title: How Saudi E-Invoicing Works
description: The ideas behind ZATCA Phase 2 in plain words - devices, CSRs, CSIDs, the invoice chain, and the difference between reporting and clearance.
canonical: python
---

# How e-invoicing works

You can build and sign invoices without knowing any of this. Read it before you
connect to ZATCA.

## Your system is a "device"

ZATCA registers each system that issues invoices, such as a till, a branch server or a web
backend, and calls it an *EGS unit*. Each device has its own private key, certificate and
sequence of invoices.

## A device gets credentials once

```mermaid
%%{init: {"flowchart": {"rankSpacing": 24}}}%%
flowchart LR
    A["Key<br>and CSR"] --> B["Compliance<br>credentials"]
    B --> C["Sample<br>invoices"]
    C --> D["Production<br>credentials"]
```

1. The device creates a private key and a certificate request (**CSR**).
2. You enter a one-time password (**OTP**) from the Fatoora portal and send the
   CSR. ZATCA returns temporary *compliance* credentials.
3. You send sample invoices with them, so ZATCA can check your output.
4. ZATCA returns *production* credentials: a certificate, a token and a secret.

ZATCA calls these credentials a **CSID**. They expire, so plan to renew them.
A renewal goes through the same steps, with a new key and certificate request.

## Two kinds of invoice, two ways to send

Your system signs both kinds. What differs is who gets the invoice first: the buyer or ZATCA.

A **simplified** (B2C) invoice, such as a shop receipt, goes to the buyer at once. You
*report* it afterwards, within 24 hours:

```mermaid
%%{init: {"sequence": {"mirrorActors": false, "actorMargin": 24, "width": 120}, "themeVariables": {"signalColor": "#8a827d", "actorLineColor": "#8a827d"}}}%%
sequenceDiagram
    participant B as Buyer
    participant S as Your system
    participant Z as ZATCA
    Note over S: Signs the invoice
    S->>B: Invoice with QR code
    S->>Z: Report within 24 hours
    Z-->>S: Reported
```

A **standard** (B2B) invoice, to a company, goes to ZATCA first. ZATCA *clears* it: it checks the
invoice, adds its own stamp and sends it back. The buyer gets that copy, not the one you signed:

```mermaid
%%{init: {"sequence": {"mirrorActors": false, "actorMargin": 24, "width": 120}, "themeVariables": {"signalColor": "#8a827d", "actorLineColor": "#8a827d"}}}%%
sequenceDiagram
    participant B as Buyer
    participant S as Your system
    participant Z as ZATCA
    Note over S: Signs the invoice
    S->>Z: Ask for clearance
    Z-->>S: Invoice with ZATCA's stamp
    S->>B: Cleared invoice
```

The same in a table:

| | Simplified (B2C) | Standard (B2B) |
| --- | --- | --- |
| Example | A shop receipt | An invoice to a company |
| Who signs | Your system | Your system, then ZATCA adds its own stamp |
| You send it | Within 24 hours (**reporting**) | Before the buyer gets it (**clearance**) |
| The buyer gets | Your signed invoice | The invoice ZATCA sends back |

Credit and debit notes follow the same split.

## Invoices form a chain

Every invoice from a device carries a counter that goes up by one, and the hash of
the invoice before it, so a missing or edited invoice breaks the chain. All documents of
the device share one chain: standard and simplified invoices, credit notes and debit notes.

The first invoice has the counter 1. No invoice came before it, so it uses a fixed value as the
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
