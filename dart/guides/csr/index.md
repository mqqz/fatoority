# Create a CSR and private key

Source: https://docs.fatoority.com/dart/guides/csr/

A CSR introduces your device to ZATCA. You create it once per device, together
with the private key that will sign its invoices.

You need [a project with the package installed](https://docs.fatoority.com/dart/#set-up-a-project) and
a file that describes the device. Start with the sample:

```sh
curl -O https://docs.fatoority.com/assets/examples/csr.properties
```

Save this file, or [download it](https://github.com/mqqz/fatoority/blob/main/bindings/dart/example/csr.dart):

```dart title="bin/main.dart"
// Creates a signing key and a certificate request for a device.
import 'dart:io';

import 'package:fatoority/fatoority.dart';

({String csrPem, String keyPem}) createCsr(
  String properties,
  Environment environment,
) {
  final key = SigningKey.generate();
  try {
    final csr = CsrProperties.parse(properties).build(key, environment);
    return (csrPem: csr.toPem(), keyPem: key.toPem());
  } finally {
    key.dispose();
  }
}

void main() {
  final (:csrPem, :keyPem) = createCsr(
    File('csr.properties').readAsStringSync(),
    Environment.nonProduction,
  );
  File('csr.pem').writeAsStringSync(csrPem);
  // In production, keep the key in secure storage instead of a plain file.
  File('key.pem').writeAsStringSync(keyPem);
  print('Saved csr.pem and key.pem');
}

```

Run it:

```sh
dart run bin/main.dart
```

You should see:

```text
Saved csr.pem and key.pem
```

**Keep `key.pem` secret**

Send ZATCA the CSR only. If you lose the key, you need a new CSR and a new
certificate.

## Describe your own device

| Property | Example | What it is |
| --- | --- | --- |
| `csr.common.name` | `TST-886431145-399999999900003` | A name for the device |
| `csr.serial.number` | `1-TST\|2-TST\|3-ed22f1d8-...` | Maker, model and serial number of your solution |
| `csr.organization.identifier` | `399999999900003` | Your VAT number |
| `csr.organization.unit.name` | `Riyadh Branch` | The branch |
| `csr.organization.name` | `Example Store LTD` | The legal name |
| `csr.country.name` | `SA` | The country |
| `csr.invoice.type` | `1100` | First digit: standard invoices. Second digit: simplified invoices. `1` means yes. |
| `csr.location.address` | `RRRD2929` | The branch address |
| `csr.industry.business.category` | `Retail` | Your line of business |

## Choose the environment

The example makes a CSR for the sandbox. Pass another
`Environment` for simulation or production. Use the same one for the API
client later.

## Next

- [Get credentials with the CSR](https://docs.fatoority.com/dart/guides/api/#get-credentials)
- [Create a CSR for a key in an HSM or KMS](https://docs.fatoority.com/dart/guides/external-signing/)
- [CSR reference](https://docs.fatoority.com/dart/reference/csr/)
