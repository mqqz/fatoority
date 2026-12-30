[All types](https://docs.fatoority.com/kotlin/reference/api/)

# LocallyValidatedInvoice

Source: https://docs.fatoority.com/kotlin/reference/api/LocallyValidatedInvoice/

A signed invoice that passed the local checks before issuance, with its evidence.

Only that validation creates one; it cannot be built from a report. It does not mean that ZATCA accepted or cleared the invoice, that the certificate is trusted or not revoked, or that no other invoice took the same chain position.

```kotlin
class LocallyValidatedInvoice : AutoCloseable
```

## Properties

| Property | Description |
| --- | --- |
| `warnings: List<ZatcaFindingData>` | Every warning: those of the profile report, then those about the certificate. The items are copies: they stay valid after `close`, and have nothing to close. |

## Methods

### `close`

```kotlin
fun close()
```

Release the native object. Safe to call twice.

### `invoice`

```kotlin
fun invoice(): SignedInvoice
```

The invoice that was checked, with exactly the same XML.

### `report`

```kotlin
fun report(): IssuanceReport
```

The whole evidence, to store. Its outcome is always `Passed`.
