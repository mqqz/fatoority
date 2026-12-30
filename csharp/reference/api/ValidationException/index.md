[All types](https://docs.fatoority.com/csharp/reference/api/)

# ValidationException

Source: https://docs.fatoority.com/csharp/reference/api/ValidationException/

Input is well-formed but fails invoice, CSR, or schema validation rules (code 2).

```csharp
public class ValidationException : FatooraException
```

## Constructor

### `ValidationException`

```csharp
ValidationException(string message, string detailsJson = "{}")
```
