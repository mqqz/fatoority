[All types](https://docs.fatoority.com/python/reference/api/)

# InvoiceNote

Source: https://docs.fatoority.com/python/reference/api/InvoiceNote/

An invoice note; `language_id` is `None` when the note has no language.

## Constructor

### `InvoiceNote`

```python
InvoiceNote(text: str, language_id: Optional[str] = None)
```

## Properties

| Property |
| --- |
| `text: str` |
| `language_id: Optional[str]` |
| `language: str` The note language, `"en"` when the note has none. |
