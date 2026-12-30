[All types](https://docs.fatoority.com/python/reference/api/)

# ComplianceRequired

Source: https://docs.fatoority.com/python/reference/api/ComplianceRequired/

A renewal whose new certificate must pass the compliance checks first.

Send sample invoices with `credentials`, then exchange them through `ZatcaClient.request_production_csid`. They cannot report or clear invoices.

## Constructor

### `ComplianceRequired`

```python
ComplianceRequired(credentials: ComplianceCsid)
```

## Properties

| Property |
| --- |
| `credentials: ComplianceCsid` |
