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
| The first counter is 1 | [ZATCA staff](https://zatca1.discourse.group/t/first-invoice-counter-value/679/2) in the developer community. [A member](https://zatca1.discourse.group/t/new-software-icv-egs/7201/2) says the same for a new device. |
| Standard and simplified documents of a device share one chain | Members of the developer community, in [the accepted answer](https://zatca1.discourse.group/t/icv-pih-for-two-type-invoices-standard-simplified-in-same-device/1799/7) and [an earlier one](https://zatca1.discourse.group/t/icv-pih-for-two-type-invoices-standard-simplified-in-same-device/1799/2). No staff account answered in that thread. |

"Staff" on these pages means an account that the forum marks as staff: a moderator or an administrator.
The forum's data for each post has that mark, which we read on 2026-12-27. Other accounts are "members", also
where they answer for ZATCA, sign as its team, or have the forum title "Leader". The difference matters where
the sources disagree.

## Not confirmed

- **The first counter in a published standard.** None of the documents above names it. We only have
  the staff answer.
- **One chain for standard and simplified documents.** Only members say so.
- **The counter after a renewal.** The sources disagree, see [below](#the-counter-after-a-renewal).
- **What ZATCA does about a gap.** The guideline says that the sequence is checked later and not when
  an invoice arrives. We have not tested it.

### The counter after a renewal

The answers in three threads tie the chain to the CSID. Only the first thread is about renewals, and
the two answers that name a restart after a renewal are from a member, not from staff:

| Source | What it says |
| --- | --- |
| [A member with the forum title "Leader", May 2024](https://zatca1.discourse.group/t/invoice-counter-value-reset/659/3), the accepted answer | "Yes ICV sequence is per CSID", and it is reset "Upon revocation of CSID" |
| [The same member, November 2024](https://zatca1.discourse.group/t/invoice-counter-value-reset/659/5) | "yes every time CSID is revoked or renewed, Invoice Counter Value (ICV) should start from 1 again on the new CSID" |
| [Another member, June 2024](https://zatca1.discourse.group/t/icv-pih-for-two-type-invoices-standard-simplified-in-same-device/1799/2) | "This sequence is associated with each device/PCISID onboarded" |
| [Staff, June 2025](https://zatca1.discourse.group/t/new-software-icv-egs/7201/7) | The first invoice "from a new EGS (new PCSID)" has the initial previous hash. The question was about new software, not about a renewal. |

Against a restart:

| Source | What it says |
| --- | --- |
| The Implementation Resolution, linked above | The counter cannot be reset |
| [Staff, August 2023](https://zatca1.discourse.group/t/invoice-counter-value-reset/659/2) | "There is no rule that the ICV must be reset in the same active EGS unit, by the way you shouldn't" |

A user then asked staff to confirm the restart after a renewal, and got no reply. So no staff account
and no published document says that the counter starts again after a renewal, and the library
does not decide: the application chooses between `first` and `after`, and
the production guide tells it to ask ZATCA.

## What the library cannot know

A position is a calculation on the values it gets. It cannot tell whether they belong to the last
invoice, or whether another process used them at the same time. The application stores them and
locks them.
