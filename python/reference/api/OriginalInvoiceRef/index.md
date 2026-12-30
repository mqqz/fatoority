[All types](https://docs.fatoority.com/python/reference/api/)

# OriginalInvoiceRef

Source: https://docs.fatoority.com/python/reference/api/OriginalInvoiceRef/

A reference to another document: the billing reference of a credit or debit note, or a line's document reference (a prepayment invoice).

`uuid` accepts `uuid.UUID` or text and `issue_date` a `datetime.date` or `"YYYY-MM-DD"`; `issue_time` is `HH:MM:SS` (AST) or `HH:MM:SSZ` (UTC).

## Constructor

### `OriginalInvoiceRef`

```python
OriginalInvoiceRef(
    id: str,
    uuid: Optional[str] = None,
    issue_date: Optional[date] = None,
    issue_time: Optional[str] = None,
    document_type_code: Optional[str] = None
)
```

## Properties

| Property |
| --- |
| `id: str` |
| `uuid: Optional[str]` |
| `issue_date: Optional[date]` |
| `issue_time: Optional[str]` |
| `document_type_code: Optional[str]` |
