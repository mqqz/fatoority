[All types](https://docs.fatoority.com/java/reference/api/)

# ZatcaValidationReport

Source: https://docs.fatoority.com/java/reference/api/ZatcaValidationReport/

Owned results of local ZATCA validation with explicit stage coverage.

Completion and validity describe only the local profile; they do not establish acceptance by ZATCA or certificate issuer trust.

```java
class ZatcaValidationReport implements AutoCloseable
```

## Methods

### `close`

```java
void close()
```

Release the native object. Safe to call twice.

### `getSchemaVersion`

```java
long getSchemaVersion()
```

Version of the report's serialized format.

### `getProfile`

```java
String getProfile()
```

Identifier of the validation profile (the ZATCA SDK release it mirrors).

### `getEvaluatedAt`

```java
String getEvaluatedAt()
```

RFC 3339 instant used for time-dependent rules.

### `isComplete`

```java
boolean isComplete()
```

Whether every required stage finished exactly once.

### `hasErrors`

```java
boolean hasErrors()
```

Whether any stage, including an incomplete stage, reported an error.

### `isValid`

```java
boolean isValid()
```

Whether validation is complete and contains no error findings.

### `getStages`

```java
List<ZatcaStageReportData> getStages()
```

The report of each stage, in order.

The items are copies: they stay valid after `close`, and have nothing to close.

### `getStagesLen`

```java
BigInteger getStagesLen()
```

Deprecated: use `getStages()`.

### `stage`

```java
ZatcaStageReport stage(BigInteger index)
```

Deprecated: use `getStages()`.

### `toJson`

```java
String toJson()
```

The report serialized as JSON, including the derived `is_complete`, `has_errors` and `is_valid` fields.
