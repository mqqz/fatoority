[All types](https://docs.fatoority.com/java/reference/api/)

# ClearedInvoiceException

Source: https://docs.fatoority.com/java/reference/api/ClearedInvoiceException/

The cleared invoice in a response is unreadable or not the submitted one, or its signature could not be verified (code 3).

It does not mean that ZATCA rejected the invoice, so do not issue the invoice again. `ClearedInvoice.verifySignature` sends nothing, so its exception has no `httpStatus`.

```java
class ClearedInvoiceException extends ParseException
```

## Constructor

### `ClearedInvoiceException`

```java
new ClearedInvoiceException(String message)
new ClearedInvoiceException(String message, String detailsJson)
```

## Methods

### `getReason`

```java
String getReason()
```

What is wrong, such as `invalid_xml` or `invoice_hash_mismatch`. New reasons can appear in any version.

### `getField`

```java
String getField()
```

The field that differs, such as `seller`, if `reason` is `field_mismatch`, otherwise `null`.
