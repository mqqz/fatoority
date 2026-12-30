[All types](https://docs.fatoority.com/javascript/reference/api/)

# ZatcaFinding

Source: https://docs.fatoority.com/javascript/reference/api/ZatcaFinding/

One validation finding.

## Properties

| Property | Description |
| --- | --- |
| `code: string` | Library-owned rule identifier, independent of message wording. |
| `severity: SeverityValue` |  |
| `layer: ValidationLayerValue` |  |
| `message: string` | Human-readable text; the wording is not a stable API. |
| `assertionSite: string \| null` | Rule assertion that produced the finding, for business-rule findings. |
| `location: ZatcaFindingLocation \| null` | `null` when the source cannot locate the finding. |
