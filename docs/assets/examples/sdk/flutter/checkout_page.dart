// A Flutter screen that issues a signed ZATCA simplified invoice and shows its QR code.
// Needs: flutter pub add fatoority qr_flutter uuid
import 'package:fatoority/fatoority.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart' show rootBundle;
import 'package:qr_flutter/qr_flutter.dart';
import 'package:uuid/uuid.dart';

/// Plain values, safe to keep after the native objects are disposed.
class IssuedInvoice {
  const IssuedInvoice(this.hash, this.qrCode, this.total, this.xml);
  final String hash;
  final String qrCode; // Base64 text for the receipt's QR code.
  final Decimal total;
  final String xml; // Report this to ZATCA within 24 hours.
}

Future<IssuedInvoice> issueInvoice({
  required InvoiceSigner signer,
  required String invoiceId,
  required int counter,
  required String previousHash,
}) async {
  final builder = InvoiceBuilder(InvoiceTypeKind.tax, InvoiceSubType.simplified)
    ..setId(invoiceId)
    ..setUuid(const Uuid().v4())
    ..setIssueDateTime(DateTime.now())
    ..setInvoiceCounter(counter)
    ..setPreviousInvoiceHash(previousHash)
    ..setCurrency('SAR')
    ..setVatCategory(VatCategory.standard)
    ..setSeller(
      name: 'Example Store',
      vatId: '399999999900003',
      otherId: '7003339333',
      scheme: 'CRN',
      address: Address(
        countryCode: 'SA',
        city: 'Riyadh',
        street: 'King Fahd Road',
        buildingNumber: '1234',
        postalCode: '12222',
        district: 'Olaya',
      ),
    )
    ..addPaymentMeans(PaymentMeans('10'))
    ..addLineItem(
      description: 'Notebook',
      quantity: Decimal.fromInt(2),
      unitCode: 'PCE',
      unitPrice: Decimal.fromInt(50),
      vatRate: Decimal.fromInt(15),
      category: VatCategory.standard,
    );
  final invoice = builder.build();
  final total = invoice.totals.taxInclusive;
  final signed = signer.sign(invoice);
  try {
    // Runs on a background isolate, so the UI keeps drawing.
    final report = await Xml.validateZatcaAsync(signed.xml, previousInvoiceHash: previousHash);
    if (!report.isValid) throw StateError('The invoice breaks ZATCA rules');
    return IssuedInvoice(signed.hash, signed.qrCode, total, signed.xml);
  } finally {
    signed.dispose();
    invoice.dispose();
  }
}

class CheckoutPage extends StatefulWidget {
  const CheckoutPage({super.key});

  @override
  State<CheckoutPage> createState() => _CheckoutPageState();
}

class _CheckoutPageState extends State<CheckoutPage> {
  // A device's first invoice uses this fixed value. Persist the counter and the
  // last invoice hash (for example with sqflite or drift) and load them here.
  String _previousHash =
      'NWZlY2ViNjZmZmM4NmYzOGQ5NTI3ODZjNmQ2OTZjNzljMmRiYzIzOWRkNGU5MWI0NjcyOWQ3M2EyN2ZiNTdlOQ==';
  int _counter = 0;
  InvoiceSigner? _signer;
  IssuedInvoice? _issued;
  String? _error;
  bool _busy = false;

  Future<void> _checkout() async {
    // One sale at a time: the next invoice needs this one's counter and hash.
    if (_busy) return;
    setState(() => _busy = true);
    try {
      // Demonstration files from assets; in production, read the key from secure storage.
      _signer ??= InvoiceSigner.fromPem(
        certPem: await rootBundle.loadString('assets/certificate.pem'),
        keyPem: await rootBundle.loadString('assets/private-key.pem'),
      );
      final issued = await issueInvoice(
        signer: _signer!,
        invoiceId: 'INV-${_counter + 1}',
        counter: _counter + 1,
        previousHash: _previousHash,
      );
      _issued = issued;
      _error = null;
      _counter += 1;
      _previousHash = issued.hash;
    } on FatooraException catch (error) {
      _error = '${error.runtimeType} (code ${error.code}): ${error.message}';
    } finally {
      _busy = false;
      if (mounted) setState(() {});
    }
  }

  @override
  void dispose() {
    _signer?.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final issued = _issued;
    return Scaffold(
      appBar: AppBar(title: const Text('ZATCA invoice')),
      body: Center(
        child: Column(
          mainAxisAlignment: MainAxisAlignment.center,
          children: [
            if (issued != null) ...[
              QrImageView(data: issued.qrCode, size: 220),
              Text('Total with VAT: ${issued.total} SAR'),
              Text('Invoice $_counter signed and validated'),
            ],
            if (_error != null) Text(_error!, style: const TextStyle(color: Colors.red)),
            FilledButton(
              onPressed: _busy ? null : _checkout,
              child: const Text('Issue invoice'),
            ),
          ],
        ),
      ),
    );
  }
}
