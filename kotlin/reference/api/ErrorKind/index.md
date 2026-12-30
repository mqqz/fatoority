[All types](https://docs.fatoority.com/kotlin/reference/api/)

# ErrorKind

Source: https://docs.fatoority.com/kotlin/reference/api/ErrorKind/

Category of a library failure; `code` is the stable numeric error code carried by `FatooraException.code`.

## Values

| Value | Meaning |
| --- | --- |
| `ErrorKind.InvalidInput` | A caller-supplied value is malformed, out of range or does not fit the client. |
| `ErrorKind.Validation` | Input is well-formed but fails invoice, CSR, or schema validation rules. |
| `ErrorKind.Parse` | Structured input, such as a properties file or an API response body, could not be parsed. |
| `ErrorKind.Xml` | XML could not be serialized, parsed, or processed. |
| `ErrorKind.Crypto` | Key handling, signing, hashing, or certificate processing failed. |
| `ErrorKind.Io` | A file or other I/O operation failed. |
| `ErrorKind.Network` | The HTTP request or response transport failed. |
| `ErrorKind.Unauthorized` | The ZATCA API rejected the supplied credentials. |
| `ErrorKind.Internal` | An internal invariant error. |
| `ErrorKind.Api` | The ZATCA API returned an error or non-accepted response. |

## Functions

### `fromCode`

```kotlin
fun fromCode(code: Int): ErrorKind?
```

The kind for a numeric error code, or `null` for a code this version does not know.

## Properties

| Property |
| --- |
| `code: Int` |
