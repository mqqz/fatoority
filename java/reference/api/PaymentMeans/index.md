[All types](https://docs.fatoority.com/java/reference/api/)

# PaymentMeans

Source: https://docs.fatoority.com/java/reference/api/PaymentMeans/

A payment method code with optional instructions and account.

```java
class PaymentMeans implements AutoCloseable
```

## Create

### `create`

```java
static PaymentMeans create(String code)
static PaymentMeans create(String code, String instruction)
```

## Methods

### `close`

```java
void close()
```

Release the native object. Safe to call twice.

### `getInstructionNotes`

```java
List<String> getInstructionNotes()
```

Notes, such as the reason for a credit note.

The items are copies: they stay valid after `close`, and have nothing to close.

### `getInstructionNotesLen`

```java
BigInteger getInstructionNotesLen()
```

Deprecated: use `getInstructionNotes()`.

### `getCode`

```java
String getCode()
```

### `getInstructionNote`

```java
String getInstructionNote()
```

### `hasAccount`

```java
boolean hasAccount()
```

### `getAccountIdentifier`

```java
String getAccountIdentifier()
```

### `getPaymentTerms`

```java
String getPaymentTerms()
```

### `withInstructionNote`

```java
PaymentMeans withInstructionNote(String value)
```

### `instructionNoteAt`

```java
String instructionNoteAt(BigInteger index)
```

Deprecated: use `getInstructionNotes()`.

### `withAccount`

```java
PaymentMeans withAccount()
PaymentMeans withAccount(String id, String terms)
```
