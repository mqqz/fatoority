[All types](https://docs.fatoority.com/java/reference/api/)

# OriginalInvoiceRef

Source: https://docs.fatoority.com/java/reference/api/OriginalInvoiceRef/

A reference to an earlier invoice, for credit notes, debit notes and prepayments.

```java
class OriginalInvoiceRef implements AutoCloseable
```

## Create

### `create`

```java
static OriginalInvoiceRef create(String id)
static OriginalInvoiceRef create(
    String id,
    String uuid,
    String date,
    String time,
    String typeCode
)
```

## Methods

### `close`

```java
void close()
```

Release the native object. Safe to call twice.

### `getIssueTime`

```java
String getIssueTime()
```

### `getDocumentTypeCode`

```java
String getDocumentTypeCode()
```

### `getId`

```java
String getId()
```

### `getUuid`

```java
String getUuid()
```

### `getIssueDate`

```java
String getIssueDate()
```
