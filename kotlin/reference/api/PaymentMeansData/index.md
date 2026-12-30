[All types](https://docs.fatoority.com/kotlin/reference/api/)

# PaymentMeansData

Source: https://docs.fatoority.com/kotlin/reference/api/PaymentMeansData/

A means of payment.

Plain data copied from `PaymentMeans`, with nothing to close.

## Properties

| Property | Description |
| --- | --- |
| `code: String` | The UNTDID 4461 code, such as `10` for cash. |
| `instructionNote: String?` | The first of the notes, or null when there is none. |
| `hasAccount: Boolean` | Whether the XML states a payee account, even an empty one. |
| `accountIdentifier: String?` | The payee's account, such as an IBAN. |
| `paymentTerms: String?` | The payment terms. |
| `instructionNotes: List<String>` | Notes, such as the reason for a credit note. |
