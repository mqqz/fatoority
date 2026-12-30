[All types](https://docs.fatoority.com/kotlin/reference/api/)

# ApiException

Source: https://docs.fatoority.com/kotlin/reference/api/ApiException/

The ZATCA API returned an error or non-accepted response (code 10).

```kotlin
class ApiException : FatooraException
```

## Constructor

### `ApiException`

```kotlin
ApiException(message: String, detailsJson: String = "{}")
```
