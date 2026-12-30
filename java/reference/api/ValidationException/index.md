[All types](https://docs.fatoority.com/java/reference/api/)

# ValidationException

Source: https://docs.fatoority.com/java/reference/api/ValidationException/

Input is well-formed but fails invoice, CSR, or schema validation rules (code 2).

```java
class ValidationException extends FatooraException
```

## Constructor

### `ValidationException`

```java
new ValidationException(String message)
new ValidationException(String message, String detailsJson)
```
