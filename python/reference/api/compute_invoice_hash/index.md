[All types](https://docs.fatoority.com/python/reference/api/)

# compute_invoice_hash

Source: https://docs.fatoority.com/python/reference/api/compute_invoice_hash/

Calculate the base64 invoice hash of invoice XML, signed or not.

The next invoice needs it as its `previous_invoice_hash`. It is not a checksum of the text: the signature and the QR code are left out. This does not check the signature or the hash inside the invoice; `SignedInvoice.from_xml` does.

```python
compute_invoice_hash(xml: str) -> str
```
