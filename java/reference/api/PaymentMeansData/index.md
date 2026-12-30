[All types](https://docs.fatoority.com/java/reference/api/)

# PaymentMeansData

Source: https://docs.fatoority.com/java/reference/api/PaymentMeansData/

A means of payment.

Plain data copied from `PaymentMeans`, with nothing to close.

## Methods

### `getCode`

```java
String getCode()
```

The UNTDID 4461 code, such as `10` for cash.

### `getInstructionNote`

```java
String getInstructionNote()
```

The first of the notes, or null when there is none.

### `hasAccount`

```java
boolean hasAccount()
```

Whether the XML states a payee account, even an empty one.

### `getAccountIdentifier`

```java
String getAccountIdentifier()
```

The payee's account, such as an IBAN.

### `getPaymentTerms`

```java
String getPaymentTerms()
```

The payment terms.

### `getInstructionNotes`

```java
List<String> getInstructionNotes()
```

Notes, such as the reason for a credit note.
