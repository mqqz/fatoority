[All types](https://docs.fatoority.com/python/reference/api/)

# begin_signing_xml

Source: https://docs.fatoority.com/python/reference/api/begin_signing_xml/

Prepare invoice XML for an external signer (HSM, KMS, ...).

Sign `pending.prehash` as-is, then call `finish_der` or `finish_raw` for the signed XML.

```python
begin_signing_xml(xml: str, certificate: Certificate) -> PendingXmlSignature
```
