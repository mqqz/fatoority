# Sign with an HSM or KMS

Source: https://docs.fatoority.com/c/guides/external-signing/

Your private key can stay inside an HSM or a cloud KMS, where fatoority never sees it.
Your application passes 32 bytes to the key service, and the signature back:

```mermaid
%%{init: {"sequence": {"mirrorActors": false, "actorMargin": 24, "width": 120}, "themeVariables": {"signalColor": "#8a827d", "actorLineColor": "#8a827d"}}}%%
sequenceDiagram
    participant F as fatoority
    participant A as Your app
    participant K as HSM or KMS
    A->>F: 1. Begin: invoice, certificate
    F-->>A: 32 bytes, the prehash
    A->>K: 2. Sign the prehash
    K-->>A: Signature
    A->>F: 3. Finish: signature
    F-->>A: Signed invoice
```

Before it gives you the invoice, fatoority checks that the signature fits the certificate.

You do this for the CSR once, with the public key instead of a certificate, and then for every
invoice. The certificate comes from [your credentials](https://docs.fatoority.com/c/guides/api/#use-the-certificate).

You need [a project with the package installed](https://docs.fatoority.com/c/#set-up-a-project) and
these practice files:

```sh
curl -O https://docs.fatoority.com/assets/examples/csr.properties
curl -O https://docs.fatoority.com/assets/examples/invoice.xml
curl -O https://docs.fatoority.com/assets/examples/public-key.pem
curl -O https://docs.fatoority.com/assets/examples/certificate.pem
curl -O https://docs.fatoority.com/assets/examples/private-key.pem
```

`private-key.pem` only plays the part of the HSM here.

## Sign

This prints the prehash and stops, where your program would call the HSM or KMS
([full program](https://github.com/mqqz/fatoority/blob/main/bindings/c/examples/external_signing.c)).

```c
if (fatoora_certificate_from_der(cert_der, cert_len, &certificate, &error) != FATOORA_OK ||
    fatoora_xml_begin_signing(xml, certificate, &pending, &error) != FATOORA_OK) goto failed;
FatooraBytesView prehash = {0}; /* valid while `pending` is alive */
if (fatoora_pending_xml_signature_prehash(pending, &prehash, &error) != FATOORA_OK) goto failed;
for (size_t i = 0; i < prehash.len; i++) printf("%02x", prehash.data[i]);
printf("\n");
/* Sign the 32 bytes as-is with the HSM, then call
 * fatoora_pending_xml_signature_finish_der (DER) or ..._finish_raw (r || s). */
```

For the CSR, start with `fatoora_csr_properties_begin_signing`. For an invoice you
built, use `fatoora_finalized_invoice_begin_signing`.

## The prehash

**Sign the 32 bytes as they are. Do not hash them again.** Most KMS services call
this signing a *digest*.

If the signature does not match, the finish step fails, and ZATCA never sees a badly
signed invoice. To try again, start from the begin step.

## Settings for your provider

The key must use the curve **secp256k1**. Each provider returns the signature in one
of two formats, so tell fatoority which one you have.

| Provider | Settings | Signature format |
| --- | --- | --- |
| AWS KMS | Key `ECC_SECG_P256K1`, `MessageType=DIGEST`, `ECDSA_SHA_256` | DER |
| Google Cloud KMS | `EC_SIGN_SECP256K1_SHA256`, send it as the SHA-256 digest | DER |
| Azure Key Vault | `ES256K`, sign the digest | raw |
| PKCS#11 HSM | `CKM_ECDSA` | raw |
| OpenSSL | `openssl pkeyutl -sign` | DER |

Use the `_finish_der` or the `_finish_raw` function of the pending object.

Only OpenSSL is part of our automated tests. Try the others with your account
before you rely on them.

## Public keys

The CSR needs the public half of your key.

| What your provider gives you | Load it with |
| --- | --- |
| DER bytes, as from AWS | `fatoora_public_key_from_spki_der` |
| `BEGIN PUBLIC KEY` text, as from Google | `fatoora_public_key_from_spki_pem` |
| The curve point (`04`, then X and Y) | `fatoora_public_key_from_sec1` |

PKCS#11 wraps the point in an extra DER layer (an OCTET STRING); remove it first.
For an Azure JWK, join the byte `04`, `x` and `y`.

To check that a certificate belongs to your key,
[read its public key](https://docs.fatoority.com/c/reference/invoice-signing/#public-key) and compare the two.

## Next

- [Validate the signed invoice](https://docs.fatoority.com/c/guides/validation/)
- [Get credentials with the CSR](https://docs.fatoority.com/c/guides/api/#get-credentials)
