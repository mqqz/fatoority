[All types](https://docs.fatoority.com/java/reference/api/)

# InvoiceFlag

Source: https://docs.fatoority.com/java/reference/api/InvoiceFlag/

Optional invoice flags, such as export or self-billed.

## Values

| Value |
| --- |
| `InvoiceFlag.ThirdParty` |
| `InvoiceFlag.Nominal` |
| `InvoiceFlag.Export` |
| `InvoiceFlag.Summary` |
| `InvoiceFlag.SelfBilled` |

## Methods

### `getBit`

```java
int getBit()
```

The flag's bit within the invoice flag mask.
