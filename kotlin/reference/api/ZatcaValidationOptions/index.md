[All types](https://docs.fatoority.com/kotlin/reference/api/)

# ZatcaValidationOptions

Source: https://docs.fatoority.com/kotlin/reference/api/ZatcaValidationOptions/

Options for `Xml.validateZatca`. Leave out what you do not need.

## Constructor

### `ZatcaValidationOptions`

```kotlin
ZatcaValidationOptions(
    previousInvoiceHash: String? = null,
    evaluatedAt: OffsetDateTime? = null
)
```

## Properties

| Property | Description |
| --- | --- |
| `previousInvoiceHash: String?` | The hash of the invoice before this one. Without it the stage `ZatcaStage.PreviousInvoiceHash` has the status `ZatcaStageStatus.ContextRequired`, and the report is incomplete. |
| `evaluatedAt: OffsetDateTime?` | The time for the time-dependent rules, now if null. |
