[All types](https://docs.fatoority.com/csharp/reference/api/)

# ErrorKind

Source: https://docs.fatoority.com/csharp/reference/api/ErrorKind/

Category of a library failure; each value is the stable numeric error code.

## Values

| Value | Meaning |
| --- | --- |
| `ErrorKind.InvalidInput = 1` | A caller-supplied value is malformed, out of range or does not fit the client. |
| `ErrorKind.Validation = 2` | Input is well-formed but fails invoice, CSR, or schema validation rules. |
| `ErrorKind.Parse = 3` | Structured input, such as a properties file or an API response body, could not be parsed. |
| `ErrorKind.Xml = 4` | XML could not be serialized, parsed, or processed. |
| `ErrorKind.Crypto = 5` | Key handling, signing, hashing, or certificate processing failed. |
| `ErrorKind.Io = 6` | A file or other I/O operation failed. |
| `ErrorKind.Network = 7` | The HTTP request or response transport failed. |
| `ErrorKind.Unauthorized = 8` | The ZATCA API rejected the supplied credentials. |
| `ErrorKind.Internal = 9` | An internal invariant error. |
| `ErrorKind.Api = 10` | The ZATCA API returned an error or non-accepted response. |
