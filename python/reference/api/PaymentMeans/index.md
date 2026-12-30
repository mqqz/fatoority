[All types](https://docs.fatoority.com/python/reference/api/)

# PaymentMeans

Source: https://docs.fatoority.com/python/reference/api/PaymentMeans/

A payment means: the UNTDID 4461 `code` (`"10"` cash, `"30"` credit transfer, ...), instruction notes, and an optional payee account.

## Constructor

### `PaymentMeans`

```python
PaymentMeans(
    code: str,
    instruction_notes: tuple[str, ...] = (),
    account_identifier: Optional[str] = None,
    payment_terms: Optional[str] = None
)
```

## Properties

| Property |
| --- |
| `code: str` |
| `instruction_notes: tuple[str, ...]` Notes, such as the reason for a credit note. |
| `account_identifier: Optional[str]` |
| `payment_terms: Optional[str]` |
| `instruction_note: Optional[str]` The first instruction note, or `None`. |

## Methods

### `has_account`

```python
has_account() -> bool
```

Whether a payee account identifier or payment terms are set.

### `with_instruction_note`

```python
with_instruction_note(value: str) -> PaymentMeans
```

Return a copy with `value` appended to the instruction notes.

### `with_account`

```python
with_account(id: Optional[str]=None, terms: Optional[str]=None) -> PaymentMeans
```

Return a copy with the payee account identifier and payment terms set.
