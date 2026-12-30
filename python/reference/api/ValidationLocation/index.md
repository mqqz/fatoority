[All types](https://docs.fatoority.com/python/reference/api/)

# ValidationLocation

Source: https://docs.fatoority.com/python/reference/api/ValidationLocation/

Where a finding applies: a model field path, an XPath, or XML line/column.

## Constructor

### `ValidationLocation`

```python
ValidationLocation(
    kind: ValidationLocationKind,
    path: Optional[str] = None,
    line: Optional[int] = None,
    column: Optional[int] = None
)
```

## Properties

| Property |
| --- |
| `kind: ValidationLocationKind` |
| `path: Optional[str]` |
| `line: Optional[int]` |
| `column: Optional[int]` |
