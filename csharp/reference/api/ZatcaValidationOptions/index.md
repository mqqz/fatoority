[All types](https://docs.fatoority.com/csharp/reference/api/)

# ZatcaValidationOptions

Source: https://docs.fatoority.com/csharp/reference/api/ZatcaValidationOptions/

Options for `Xml.ValidateZatca`. Leave out what you do not need.

## Properties

| Property | Description |
| --- | --- |
| `string? PreviousInvoiceHash { get; init; }` | The hash of the invoice before this one. Without it the stage `ZatcaStage.PreviousInvoiceHash` has the status `ZatcaStageStatus.ContextRequired`, and the report is incomplete. |
| `DateTimeOffset? EvaluatedAt { get; init; }` | The time for the time-dependent rules; now if null. |
