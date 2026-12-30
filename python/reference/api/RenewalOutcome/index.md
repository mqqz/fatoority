[All types](https://docs.fatoority.com/python/reference/api/)

# RenewalOutcome

Source: https://docs.fatoority.com/python/reference/api/RenewalOutcome/

What ZATCA returned for `ZatcaClient.renew_csid`. Match on it, and keep the current production credentials until you have the new ones.

```python
RenewalOutcome = Union[ComplianceRequired, Renewed]
```
