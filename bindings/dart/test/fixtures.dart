import 'dart:io';
import 'dart:typed_data';

import 'package:fatoority/fatoority.dart';

const _root = '../../fatoora-core/tests/fixtures';

final invoiceXml = File(
  '$_root/sdk-parity/cases/simplified-invoice/input.xml',
).readAsStringSync();
final standardXml = File(
  '$_root/sdk-parity/cases/standard-invoice/input.xml',
).readAsStringSync();

/// A synthetic signed invoice at a device's first chain position.
final issuedXml = File('$_root/issuance/first-invoice.xml').readAsStringSync();

/// A submitted standard invoice, and the bodies of two answers to it.
final submittedXml = File('$_root/clearance/submitted.xml').readAsStringSync();
final sandboxClearance = File(
  '$_root/clearance/sandbox-202.json',
).readAsBytesSync();
final syntheticClearance = File(
  '$_root/clearance/synthetic-200.json',
).readAsBytesSync();

/// ZATCA's example of its answer while clearance is disabled.
final clearanceDisabled = File(
  '$_root/clearance/specification-303.json',
).readAsStringSync();

/// The JSON that the released 0.8.0 command line tool wrote.
final storedSubmission = File(
  '$_root/submissions/simplified-invoice-0.8.0.json',
).readAsStringSync();
final certificateDer = File(
  '$_root/sdk-parity/credentials/certificate.der',
).readAsBytesSync();
final privateKeyDer = File(
  '$_root/sdk-parity/credentials/private-key.der',
).readAsBytesSync();

/// The certificate as ZATCA sends it in `binarySecurityToken`.
final securityToken = _tokenFile.readAsStringSync().trim();
final _tokenFile = File('$_root/certs/zatca_cert_b64.txt');

/// A synthetic certificate with a P-256 key.
final p256CertificatePem = File(
  '$_root/certs/synthetic_p256.pem',
).readAsStringSync();
final csrProperties = File(
  '$_root/csr-configs/csr-config-example-EN.properties',
).readAsStringSync();

/// The initial previous-invoice hash.
const previousInvoiceHash =
    'NWZlY2ViNjZmZmM4NmYzOGQ5NTI3ODZjNmQ2OTZjNzljMmRiYzIzOWRkNGU5MWI0NjcyOWQ3M2EyN2ZiNTdlOQ==';

InvoiceSigner newSigner() =>
    InvoiceSigner.fromDer(certDer: certificateDer, keyDer: privateKeyDer);

SignedInvoice signedInvoice() =>
    newSigner().sign(FinalizedInvoice.fromXml(invoiceXml));

Uint8List uncompressedPublicKey() =>
    // PKCS#8 for secp256k1 ends with the 65-byte uncompressed public point.
    privateKeyDer.sublist(privateKeyDer.length - 65);
