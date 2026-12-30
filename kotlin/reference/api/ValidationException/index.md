[All types](https://docs.fatoority.com/kotlin/reference/api/)

# ValidationException

Source: https://docs.fatoority.com/kotlin/reference/api/ValidationException/

Input is well-formed but fails invoice, CSR, or schema validation rules (code 2).

```kotlin
class ValidationException : FatooraException
```

## Constructor

### `ValidationException`

```kotlin
ValidationException(message: String, detailsJson: String = "{}")
```
