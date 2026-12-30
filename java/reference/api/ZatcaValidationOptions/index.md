[All types](https://docs.fatoority.com/java/reference/api/)

# ZatcaValidationOptions

Source: https://docs.fatoority.com/java/reference/api/ZatcaValidationOptions/

Options for `Xml.validateZatca`. Leave out what you do not need.

## Constructor

### `ZatcaValidationOptions`

```java
new ZatcaValidationOptions()
new ZatcaValidationOptions(String previousInvoiceHash)
new ZatcaValidationOptions(String previousInvoiceHash, OffsetDateTime evaluatedAt)
```

## Methods

### `getPreviousInvoiceHash`

```java
String getPreviousInvoiceHash()
```

The hash of the invoice before this one. Without it the stage `ZatcaStage.PreviousInvoiceHash` has the status `ZatcaStageStatus.ContextRequired`, and the report is incomplete.

### `getEvaluatedAt`

```java
OffsetDateTime getEvaluatedAt()
```

The time for the time-dependent rules, now if null.
