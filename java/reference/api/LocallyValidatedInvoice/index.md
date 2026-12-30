[All types](https://docs.fatoority.com/java/reference/api/)

# LocallyValidatedInvoice

Source: https://docs.fatoority.com/java/reference/api/LocallyValidatedInvoice/

A signed invoice that passed the local checks before issuance, with its evidence.

Only that validation creates one; it cannot be built from a report. It does not mean that ZATCA accepted or cleared the invoice, that the certificate is trusted or not revoked, or that no other invoice took the same chain position.

```java
class LocallyValidatedInvoice implements AutoCloseable
```

## Methods

### `close`

```java
void close()
```

Release the native object. Safe to call twice.

### `getWarnings`

```java
List<ZatcaFindingData> getWarnings()
```

Every warning: those of the profile report, then those about the certificate.

The items are copies: they stay valid after `close`, and have nothing to close.

### `invoice`

```java
SignedInvoice invoice()
```

The invoice that was checked, with exactly the same XML.

### `report`

```java
IssuanceReport report()
```

The whole evidence, to store. Its outcome is always `Passed`.
