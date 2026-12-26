---
title: Invoice chain evidence and open questions
description: What is confirmed about ZATCA's invoice counter and previous invoice hash, where it comes from, what is still uncertain, and what the chain position does about it.
---

# Invoice chain evidence

`ChainPosition` in `fatoora-core/src/invoice/chain.rs` works out the invoice counter value (ICV) and
the previous invoice hash (PIH) of the next invoice.

## The first previous hash is encoded differently

| Value | Encoding | Length |
| --- | --- | --- |
| Hash of an invoice | Base64 of the 32 digest bytes | 44 characters |
| Previous hash of the first invoice | Base64 of the *hexadecimal text* of SHA-256 of `0` | 88 characters |

So the first value is not a hash that any invoice can have. `ChainPosition::first` uses it, and
`ChainPosition::after` accepts only the first form. That also catches a hash that was stored as
hexadecimal and then encoded in Base64. The low-level `InvoiceHash::parse` and the local ZATCA check
still accept both forms.

## Confirmed

| Rule | Source |
| --- | --- |
| The previous hash of the first invoice is `NWZlY2Vi...OQ==` | Rule BR-KSA-26 in the [XML Implementation Standard](https://zatca.gov.sa/ar/E-Invoicing/SystemsDevelopers/Documents/20230519_ZATCA_Electronic_Invoice_XML_Implementation_Standard_%20vF.pdf) of 19 May 2023, and `Data/PIH/pih.txt` in ZATCA's SDK 238-R3.4.8 |
| Any other previous hash is Base64 of the binary SHA-256 of the previous invoice | The same rule, and section 3 of the [Security Features Implementation Standards](https://zatca.gov.sa/ar/E-Invoicing/SystemsDevelopers/Documents/20230519_ZATCA_Electronic_Invoice_Security_Features_Implementation_Standards_vF.pdf) |
| Every invoice has a counter, with digits only | Rules BR-KSA-33 and BR-KSA-34 in the XML Implementation Standard |
| The counter goes up for each invoice and each credit or debit note, and cannot be reset | [E-Invoicing Implementation Resolution](https://zatca.gov.sa/en/E-Invoicing/Introduction/LawsAndRegulations/Documents/E-Invoicing%20Implementation%20Resolution_EN.pdf) |
| A rejected document keeps its counter and hash. The next one follows it, and a corrected one gets a new counter. | [Detailed Technical Guideline](https://zatca.gov.sa/en/E-Invoicing/Introduction/Guidelines/Documents/E-invoicing-Detailed-Technical-Guideline.pdf), questions and answers |
| You do not wait for ZATCA before you issue the next invoice | The same guideline |
| The first counter is 1 | ZATCA staff, in the developer community: [first counter](https://zatca1.discourse.group/t/first-invoice-counter-value/679) and [new device](https://zatca1.discourse.group/t/new-software-icv-egs/7201) |
| Standard and simplified documents of a device share one chain | [ZATCA staff](https://zatca1.discourse.group/t/icv-pih-for-two-type-invoices-standard-simplified-in-same-device/1799) |

## Not confirmed

- **The first counter in a published standard.** None of the documents above names it. We only have
  the staff answers.
- **The counter after a renewal.** [One staff answer](https://zatca1.discourse.group/t/invoice-counter-value-reset/659)
  says that it starts at 1 again with each new CSID. The resolution says that it cannot be reset,
  and a request to confirm the answer got no reply. The library does not decide: the application
  chooses between `first` and `after`.
- **What ZATCA does about a gap.** The guideline says that the sequence is checked later and not when
  an invoice arrives. We have not tested it.

## What the library cannot know

A position is a calculation on the values it gets. It cannot tell whether they belong to the last
invoice, or whether another process used them at the same time. The application stores them and
locks them.
