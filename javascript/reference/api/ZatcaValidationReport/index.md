[All types](https://docs.fatoority.com/javascript/reference/api/)

# ZatcaValidationReport

Source: https://docs.fatoority.com/javascript/reference/api/ZatcaValidationReport/

Results of local ZATCA validation with explicit stage coverage. Completion and validity describe only the local profile; they do not establish acceptance by ZATCA or certificate issuer trust.

## Properties

| Property | Description |
| --- | --- |
| `schemaVersion: number` | Version of the report's serialized format. |
| `profile: string` | Identifier of the validation profile (the ZATCA SDK release it mirrors). |
| `evaluatedAt: string` | RFC 3339 instant used for time-dependent rules. |
| `isComplete: boolean` | Whether every required stage finished exactly once. |
| `hasErrors: boolean` | Whether any stage, including an incomplete stage, reported an error. |
| `isValid: boolean` | Whether validation is complete and contains no error findings. |
| `stages: readonly ZatcaStageReport[]` | Stage reports, in stage order. |
