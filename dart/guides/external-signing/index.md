# Sign with an HSM or KMS

Source: https://docs.fatoority.com/dart/guides/external-signing/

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
invoice. The certificate comes from [your credentials](https://docs.fatoority.com/dart/guides/api/#use-the-certificate).

You need [a project with the package installed](https://docs.fatoority.com/dart/#set-up-a-project) and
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

`kmsSign` is your call to the HSM or KMS. It takes and returns a `Uint8List`.

```dart
// kmsSign signs the 32-byte prehash as it is (no hashing) and returns a DER
// signature, for example AWS KMS Sign with MessageType DIGEST and an
// ECC_SECG_P256K1 key.
Future<String> signWithExternalKey(
  String xml,
  String certificatePem,
  Future<Uint8List> Function(Uint8List prehash) kmsSign,
) async {
  final certificate = Certificate.fromPem(certificatePem);
  final pending = Xml.beginSigning(xml, certificate);
  try {
    return pending.finishDer(await kmsSign(pending.prehash));
  } finally {
    pending.dispose();
    certificate.dispose();
  }
}
```

For the CSR, start with `properties.beginSigning(publicKey, environment)`. For an
invoice you built, use `invoice.beginSigning(certificate)`.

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

Use `finishDer` or `finishRaw`.

Only OpenSSL is part of our automated tests. Try the others with your account
before you rely on them.

## Public keys

The CSR needs the public half of your key.

| What your provider gives you | Load it with |
| --- | --- |
| DER bytes, as from AWS | `PublicKey.fromSpkiDer` |
| `BEGIN PUBLIC KEY` text, as from Google | `PublicKey.fromSpkiPem` |
| The curve point (`04`, then X and Y) | `PublicKey.fromSec1` |

PKCS#11 wraps the point in an extra DER layer (an OCTET STRING); remove it first.
For an Azure JWK, join the byte `04`, `x` and `y`.

To check that a certificate belongs to your key,
[read its public key](https://docs.fatoority.com/dart/reference/invoice-signing/#public-key) and compare the two.

## Next

- [Validate the signed invoice](https://docs.fatoority.com/dart/guides/validation/)
- [Get credentials with the CSR](https://docs.fatoority.com/dart/guides/api/#get-credentials)
