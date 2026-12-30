[All types](https://docs.fatoority.com/java/reference/api/)

# ClearedInvoice

Source: https://docs.fatoority.com/java/reference/api/ClearedInvoice/

The invoice that ZATCA returned for a clearance request, matched with the submitted one: the same content, with a new signature and QR code. Give the buyer this one.

It is not proven to come from ZATCA, and matching does not check the new signature.

```java
class ClearedInvoice implements AutoCloseable
```

## Methods

### `close`

```java
void close()
```

Release the native object. Safe to call twice.

### `getXml`

```java
String getXml()
```

The exact XML that ZATCA returned. Store it without changes.

### `getUuid`

```java
String getUuid()
```

The UUID, the same as in the submitted invoice.

### `getInvoiceHash`

```java
String getInvoiceHash()
```

The invoice hash of the returned XML, the same as of the submitted invoice.

### `getQrCode`

```java
String getQrCode()
```

The QR code to print on the invoice, in Base64.

### `verifySignature`

```java
void verifySignature()
```

Verify the new signature with the certificate inside the XML.

Success does not mean that the certificate is from ZATCA: its issuer, expiry and revocation are not checked. This always fails for an invoice from the developer sandbox, whose sample certificate does not belong to the signature.

### `signerCertificate`

```java
Certificate signerCertificate()
```

The certificate that is next to the new signature in the XML, to record who signed or to notice that the key changed. It is read and not checked: `verify_signature` says whether its key made the signature, and nothing says that it is ZATCA's. Compare `public_key_spki_der` of the certificates: the simulation signs with a P-256 key, for which `public_key` is an error. An error if the XML does not have exactly one certificate that can be read.
