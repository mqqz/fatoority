# Sign with an HSM or KMS

Source: https://docs.fatoority.com/cli/guides/external-signing/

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
invoice. The certificate comes from [your credentials](https://docs.fatoority.com/cli/guides/api/#use-the-certificate).

You need [the command line installed](https://docs.fatoority.com/cli/#set-up-a-project) and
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

The CSR, with OpenSSL standing in for the HSM:

```sh
fatoora prehash --csr-config csr.properties --public-key public-key.pem --format raw > csr.prehash
openssl pkeyutl -sign -inkey private-key.pem -in csr.prehash -out csr.sig
fatoora csr --csr-config csr.properties --public-key public-key.pem \
  --signature csr.sig --signature-format der --generated-csr csr.pem --pem
```

An invoice:

```sh
fatoora prehash --invoice invoice.xml --cert certificate.pem --format raw > invoice.prehash
openssl pkeyutl -sign -inkey private-key.pem -in invoice.prehash -out invoice.sig
fatoora sign --invoice invoice.xml --cert certificate.pem \
  --signature invoice.sig --signature-format der --signed-invoice signed.xml
```

The signature file holds bytes, so decode a base64 response from your KMS first.
For simulation or production, add `--env` to both `prehash` and `csr`.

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

Pass `--signature-format der` or `--signature-format raw`.

Only OpenSSL is part of our automated tests. Try the others with your account
before you rely on them.

## Public keys

The CSR needs the public half of your key.

`--public-key` takes the `BEGIN PUBLIC KEY` file from your provider. For the DER form,
which AWS returns, add `--public-key-format der`.

## Next

- [Validate the signed invoice](https://docs.fatoority.com/cli/guides/validation/)
- [Get credentials with the CSR](https://docs.fatoority.com/cli/guides/api/#get-credentials)
