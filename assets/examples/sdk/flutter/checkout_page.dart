// A Flutter screen that issues a signed ZATCA simplified invoice and shows
// its QR code. Needs: flutter pub add fatoority qr_flutter uuid
import 'dart:isolate';

import 'package:fatoority/fatoority.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart' show rootBundle;
import 'package:qr_flutter/qr_flutter.dart';
import 'package:uuid/uuid.dart';

/// Plain values, safe to keep after the native objects are disposed.
class IssuedInvoice {
  const IssuedInvoice(
    this.counter,
    this.hash,
    this.qrCode,
    this.total,
    this.xml,
  );
  final int counter;
  final String hash;
  final String qrCode; // Base64 text for the receipt's QR code.
  final Decimal total;
  final String xml; // Report this to ZATCA within 24 hours.
}

/// The place after [last], or the first one of the device.
ChainPosition positionAfter((int, String)? last) => switch (last) {
  (final counter, final hash) => ChainPosition.after(counter, hash),
  null => ChainPosition.first(),
};

/// The strict check, on another isolate, so the UI keeps drawing. Only
/// plain values can go there.
Future<void> checkBeforeIssuing(String xml, (int, String)? last) =>
    Isolate.run(() {
      final invoice = SignedInvoice.fromXml(xml);
      invoice.validateForIssuance(positionAfter(last)).dispose();
      invoice.dispose();
    });

/// [last] has the counter and hash of the device's last invoice.
Future<IssuedInvoice> issueInvoice({
  required InvoiceSigner signer,
  required String invoiceId,
  required (int, String)? last,
}) async {
  final position = positionAfter(last);
  final builder =
      InvoiceBuilder(InvoiceTypeKind.tax, InvoiceSubType.simplified)
        ..setId(invoiceId)
        ..setUuid(const Uuid().v4())
        ..setIssueDateTime(DateTime.now())
        ..setChainPosition(position)
        ..setCurrency('SAR')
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
    // Throws if a check fails. The invoice was not issued then, so the
    // next one takes its place.
    await checkBeforeIssuing(signed.xml, last);
    return IssuedInvoice(
      position.invoiceCounter,
      signed.invoiceHash,
      signed.qrCode,
      total,
      signed.xml,
    );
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
  // The counter and hash of the last invoice. Persist them (for example with
  // sqflite or drift) and load them here.
  (int, String)? _last;
  InvoiceSigner? _signer;
  IssuedInvoice? _issued;
  String? _error;
  bool _busy = false;

  Future<void> _checkout() async {
    // One sale at a time: the next invoice needs this one's counter and hash.
    if (_busy) return;
    setState(() => _busy = true);
    try {
      // Demonstration files from assets; in production, read the
      // key from secure storage.
      _signer ??= InvoiceSigner.fromPem(
        certPem: await rootBundle.loadString('assets/certificate.pem'),
        keyPem: await rootBundle.loadString('assets/private-key.pem'),
      );
      final issued = await issueInvoice(
        signer: _signer!,
        invoiceId: 'INV-${(_last?.$1 ?? 0) + 1}',
        last: _last,
      );
      _issued = issued;
      _error = null;
      _last = (issued.counter, issued.hash);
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
              Text('Invoice ${issued.counter} signed and validated'),
            ],
            if (_error != null)
              Text(_error!, style: const TextStyle(color: Colors.red)),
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
