import 'dart:convert';
import 'dart:io';
import 'dart:isolate';

import 'package:fatoority/fatoority.dart';
import 'package:test/test.dart';

import 'fixtures.dart';

Decimal d(String value) => Decimal.parse(value);

Address address({String city = 'الرياض', String country = 'SA'}) => Address(
  countryCode: country,
  city: city,
  street: 'Street',
  buildingNumber: '1234',
  postalCode: '12345',
  additionalNumber: '',
  district: 'حي العليا',
);

InvoiceLineItem lineItem({String quantity = '2'}) => InvoiceLineItem(
  description: 'Item',
  quantity: d(quantity),
  unitCode: 'PCE',
  unitPrice: d('10.50'),
  vatRate: d('15'),
  category: VatCategory.standard,
);

Matcher throwsNative<T extends FatooraException>([String? message]) => throwsA(
  isA<T>().having((e) => e.message, 'message', contains(message ?? '')),
);

void main() {
  group('text', () {
    test('keeps Arabic, empty and missing values apart', () {
      final value = address();
      expect(value.city, 'الرياض');
      expect(value.district, 'حي العليا');
      expect(value.additionalNumber, '');
      expect(value.additionalStreet, isNull);
      expect(value.province, isNull);
      final full = Address(
        countryCode: 'SA',
        city: 'Riyadh 💡',
        street: 'Street',
        buildingNumber: '1234',
        postalCode: '12345',
        province: 'منطقة الرياض',
      );
      expect((full.city, full.province), ('Riyadh 💡', 'منطقة الرياض'));
    });

    test('rejects unpaired surrogates and NUL', () {
      for (final bad in ['\uD800', 'a\uDC00', '\uD800\uD800', '\uD83Dx']) {
        expect(() => address(city: bad), throwsArgumentError);
      }
      expect(
        () => address(city: 'bad\u0000city'),
        throwsNative<InvalidInputException>('NUL'),
      );
    });
  });

  group('errors', () {
    test('carry a code, kind and details', () {
      final error = throwsA(
        isA<InvalidInputException>()
            .having((e) => e.code, 'code', 1)
            .having((e) => e.kind, 'kind', ErrorKind.invalidInput)
            .having((e) => e.details['value'], 'details', 'XX')
            .having((e) => e.isTransient, 'isTransient', isFalse)
            .having(
              (e) => '$e',
              'text',
              startsWith('InvalidInputException: Invalid country'),
            ),
      );
      expect(() => address(country: 'XX'), error);
      expect(
        () => SignedInvoice.fromXml('<not-closed'),
        throwsNative<XmlException>(),
      );
    });

    test('map every code to its subclass', () {
      for (final kind in ErrorKind.values) {
        final error = FatooraException.fromCode(kind.code, 'message');
        expect(error.kind, kind);
        final name = kind.name[0].toUpperCase() + kind.name.substring(1);
        expect('$error', '${name}Exception: message');
        expect('${error.runtimeType}', '${name}Exception');
      }
      final unknown = FatooraException.fromCode(99, 'message');
      expect(unknown.runtimeType, FatooraException);
      expect(unknown.kind, isNull);
    });
  });

  group('numbers', () {
    test('amounts are exact', () {
      final item = lineItem();
      expect(item.quantity, d('2'));
      expect(item.unitPrice, d('10.5'));
      expect(item.totalAmount, d('21'));
      expect(item.vatAmount, d('3.15'));
      expect(item.hasVatRate, isTrue);
      const precise = '1234.567890123456789';
      expect(lineItem(quantity: precise).quantity.toString(), precise);
      expect(Adjustment.amount(d('1e3')).value, d('1000'));
      final share = Adjustment.percentOf(base: d('200'), percent: d('10'));
      expect((share.baseAmount, share.percentage), (d('200'), d('10')));
      expect(share.reason, isNull);
      expect(share.withReason(reason: 'Sale', reasonCode: '95').reason, 'Sale');
    });

    test('amounts that do not fit are rejected, not rounded', () {
      for (final bad in ['1e40', '0.${'0' * 28}1', '1.${'1' * 28}1']) {
        expect(
          () => Adjustment.amount(d(bad)),
          throwsNative<InvalidInputException>(),
        );
      }
    });

    test('counters and counts are range checked', () {
      final builder = InvoiceBuilder(
        InvoiceTypeKind.tax,
        InvoiceSubType.standard,
      );
      expect(() => builder.setInvoiceCounter(-1), throwsRangeError);
      builder.setInvoiceCounter(0x7FFFFFFFFFFFFFFF);
      builder.dispose();
      final adjustment = AllowanceCharge(
        kind: AdjustmentKind.charge,
        amount: d('1'),
        category: VatCategory.standard,
        rate: d('15'),
      );
      expect(adjustment.exemption.reason, isNull);
      expect(() => adjustment.withTaxCategoryCount(-1), throwsRangeError);
      expect(adjustment.withTaxCategoryCount(2).taxCategoryCount, 2);
    });

    test('bytes are range checked', () {
      for (final bad in [-1, 256]) {
        expect(() => Certificate.fromDer([bad]), throwsArgumentError);
      }
      expect(
        () => Certificate.fromDer([1, 2, 3]),
        throwsNative<InvalidInputException>(),
      );
      expect(Certificate.fromDer([...certificateDer]).toDer(), certificateDer);
    });
  });

  group('invoice', () {
    InvoiceBuilder builder({
      InvoiceTypeKind kind = InvoiceTypeKind.tax,
      OriginalInvoiceRef? originalInvoice,
      String? reason,
    }) =>
        InvoiceBuilder(
            kind,
            InvoiceSubType.simplified,
            originalInvoice: originalInvoice,
            reason: reason,
          )
          ..setId('INV-1')
          ..setUuid('8e6000cf-1a98-4174-b3e7-b5d5954bc10d')
          // Riyadh wall-clock time; stored in UTC.
          ..setIssueDateTime(DateTime.parse('2024-03-01T02:30:15.999+03:00'))
          ..setCurrency('SAR')
          ..setPreviousInvoiceHash(previousInvoiceHash)
          ..setInvoiceCounter(7)
          ..setFlags({InvoiceFlag.thirdParty, InvoiceFlag.selfBilled})
          ..addPaymentMeans(PaymentMeans('10'))
          ..setSeller(
            name: 'Seller',
            address: address(),
            vatId: '399999999900003',
            otherId: '1010010000',
            scheme: 'CRN',
          )
          ..setVatCategory(VatCategory.standard)
          ..addNote('First', language: 'en')
          ..addNote('ثانية', language: 'ar')
          ..addItem(lineItem())
          ..addAllowance(
            Adjustment.amount(d('1')).withReason(reason: 'Discount'),
            VatCategory.standard,
            d('15'),
          );

    test('builds and reads back as plain data', () {
      final invoice = builder().build();
      final data = invoice.data;
      final totals = invoice.totals;
      invoice.dispose();
      expect(data.id, 'INV-1');
      expect(data.issueDateTime, DateTime.utc(2024, 2, 29, 23, 30, 15));
      expect(data.issueDate, '2024-02-29');
      expect(data.invoiceCounter, 7);
      expect(data.flags, {InvoiceFlag.thirdParty, InvoiceFlag.selfBilled});
      expect(data.seller.name, 'Seller');
      expect(data.seller.vatId, '399999999900003');
      expect(data.seller.identifiers.single.scheme, 'CRN');
      expect(data.seller.address!.city, 'الرياض');
      expect(data.buyer, isNull);
      expect(data.notes.map((note) => note.text), ['First', 'ثانية']);
      expect(data.lineItems.single.description, 'Item');
      expect(data.adjustments.single.reason, 'Discount');
      expect(data.taxCurrencyAmount, d('3'));
      expect(totals.lineExtension, d('21'));
      expect(totals.taxableAmount, d('20'));
      expect(totals.taxAmount, d('3'));
      expect(totals.taxInclusive, d('23'));
      expect(totals.vatBreakdown.single.taxAmount, d('3'));
      expect(() => data.lineItems.clear(), throwsUnsupportedError);
      expect(() => invoice.xml, throwsStateError);
    });

    test('each flag round-trips', () {
      for (final flag in InvoiceFlag.values) {
        final invoice = (builder()..setFlags({flag})).build();
        expect(FinalizedInvoice.fromXml(invoice.xml).data.flags, {flag});
      }
    });

    test('notes carry the original invoice and reason', () {
      final original = OriginalInvoiceRef('INV-0', issueDate: '2024-01-31');
      final note = builder(
        kind: InvoiceTypeKind.creditNote,
        originalInvoice: original,
        reason: 'Returned',
      ).build();
      expect(note.data.billingReferences.single.id, 'INV-0');
      expect(note.data.billingReferences.single.issueDate, '2024-01-31');
      expect(note.data.originalInvoiceReason, 'Returned');
      expect(() => builder(originalInvoice: original), throwsArgumentError);
      expect(() => builder(reason: 'Returned'), throwsArgumentError);
    });

    test('line discounts and charges are separate', () {
      final item =
          (LineItemBuilder()
                ..setItemName('Item')
                ..setInvoicedQuantity(d('1'))
                ..setInvoicedQuantityUnitCode('PCE')
                ..setItemNetPrice(d('10'))
                ..setVatRate(d('15'))
                ..setVatCategory(VatCategory.standard)
                ..addAllowance(Adjustment.amount(d('2')))
                ..addCharge(Adjustment.amount(d('3')))
                ..setLineNetAmount(d('11'))
                ..setLineVatAmount(d('1.65'))
                ..setLineAmountWithVat(d('12.65')))
              .build();
      expect(item.allowances.single.value, d('2'));
      expect(item.charges.single.value, d('3'));
    });

    test('a failed build still consumes the builder', () {
      final empty = InvoiceBuilder(
        InvoiceTypeKind.tax,
        InvoiceSubType.standard,
      );
      expect(empty.build, throwsNative<ValidationException>());
      expect(
        () => empty.setId('again'),
        throwsNative<InvalidInputException>('consumed'),
      );
      empty.dispose();
      expect(() => empty.setId('again'), throwsStateError);
    });
  });

  group('signing', () {
    test('matches the official SDK hash', () {
      expect(
        Xml.hash(invoiceXml),
        'aqY8frWKpauDQqXCsdne5hYwMQCo1DUUNKLfSAtT2mg=',
      );
    });

    test('external signatures match an in-memory key', () {
      final certificate = Certificate.fromDer(certificateDer);
      expect(certificate.vatNumber, '399999999900003');
      expect(certificate.notAfter, DateTime.utc(2029, 1, 9, 9, 19, 30));
      expect(certificate.permitsSimplifiedInvoices, isTrue);
      final signer = InvoiceSigner(
        certificate,
        SigningKey.fromDer(privateKeyDer),
      );
      expect(signer.certificate().toDer(), certificateDer);
      expect(
        () => InvoiceSigner(certificate, SigningKey.generate()),
        throwsNative<InvalidInputException>(),
      );

      final software = signer.sign(FinalizedInvoice.fromXml(invoiceXml));
      expect(software.zatcaKeySignature, isNotEmpty);
      final signature = base64.decode(software.signature);

      final invoice = FinalizedInvoice.fromXml(invoiceXml);
      final pending = invoice.beginSigning(certificate);
      final pendingXml = Xml.beginSigning(invoiceXml, certificate);
      // The pending signatures own everything they need.
      invoice.dispose();
      certificate.dispose();
      expect(pending.finishDer(signature).xml, software.xml);
      expect(pendingXml.prehash, pending.prehash);
      expect(pendingXml.finishDer(signature), software.xml);
      expect(
        () => pendingXml.finishDer(signature),
        throwsNative<InvalidInputException>('consumed'),
      );
      final prehash = pending.prehash;
      pending.dispose();
      expect(prehash, hasLength(32));
      expect(prehash, pendingXml.prehash);
    });

    test('a failed finish consumes the pending signature', () {
      final pending = FinalizedInvoice.fromXml(
        invoiceXml,
      ).beginSigning(Certificate.fromDer(certificateDer));
      expect(
        () => pending.finishRaw(List.filled(10, 0)),
        throwsNative<InvalidInputException>(),
      );
      expect(
        () => pending.finishRaw(List.filled(64, 1)),
        throwsNative<InvalidInputException>('consumed'),
      );
    });

    test('creates CSRs for keys in memory and elsewhere', () {
      final properties = CsrProperties.parse(csrProperties);
      final csr = properties.build(
        SigningKey.generate(),
        Environment.nonProduction,
      );
      expect(Csr.fromDer(csr.toDer()).subject, csr.subject);
      expect(csr.toPem(), contains('CERTIFICATE REQUEST'));
      expect(csr.extensionValuesDer, isNotEmpty);
      final pending = properties.beginSigning(
        PublicKey.fromSec1(uncompressedPublicKey()),
        Environment.production,
      );
      expect(pending.prehash, hasLength(32));
      expect(
        () => pending.finishDer([0x30]),
        throwsNative<InvalidInputException>(),
      );
    });
  });

  group('disposal', () {
    test('can repeat, then any use throws', () {
      final key = SigningKey.generate();
      final pem = key.toPem();
      final der = key.toDer();
      key.dispose();
      key.dispose();
      expect(SigningKey.fromDer(der).toPem(), pem);
      expect(key.toPem, throwsStateError);
      expect(
        () => InvoiceSigner(Certificate.fromDer(certificateDer), key),
        throwsStateError,
      );
    });
  });

  group('validation', () {
    test('returns a plain report', () {
      final report = Xml.validateZatca(
        '<wrong/>',
        evaluatedAt: DateTime.parse('2026-09-23T12:00:00+03:00'),
      );
      expect((report.isValid, report.hasErrors), (false, true));
      expect(report.evaluatedAt, DateTime.utc(2026, 9, 23, 9));
      expect(report.stages, hasLength(6));
      final stage = report.stages.first;
      expect(stage.stage, ZatcaStage.xsd);
      expect(stage.status, ZatcaStageStatus.completed);
      expect(stage.findings.first.code, 'XSD_INVALID');
      expect(stage.findings.first.severity, Severity.error);
      expect(jsonDecode(jsonEncode(report)), containsPair('is_valid', false));
      expect(
        Xml.validateZatca(invoiceXml).stages
            .firstWhere((s) => s.stage == ZatcaStage.ksa)
            .provenance!
            .sha256,
        hasLength(64),
      );
    });

    test('needs the previous hash to be complete', () {
      final xml = signedInvoice().xml;
      expect(Xml.validateZatca(xml).isComplete, isFalse);
      expect(
        Xml.validateZatca(
          xml,
          previousInvoiceHash: previousInvoiceHash,
        ).isValid,
        isTrue,
      );
    });

    test('runs in the background with the same result', () async {
      final time = DateTime.utc(2026, 9, 23);
      final signed = signedInvoice();
      final pending = Xml.validateZatcaAsync(
        signed.xml,
        previousInvoiceHash: previousInvoiceHash,
        evaluatedAt: time,
      );
      signed.dispose();
      final report = await pending;
      expect(report.isValid, isTrue);
      expect(
        report.toJson(),
        Xml.validateZatca(
          signedInvoice().xml,
          previousInvoiceHash: previousInvoiceHash,
          evaluatedAt: time,
        ).toJson(),
      );
    });

    test('background errors keep their type and details', () async {
      Xml.validate(signedInvoice().xml);
      await Xml.validateAsync(signedInvoice().xml);
      Object? direct;
      try {
        Xml.validate('<wrong/>');
      } on FatooraException catch (error) {
        direct = error;
      }
      expect(direct, isA<ValidationException>());
      await expectLater(
        Xml.validateAsync('<wrong/>'),
        throwsA(
          isA<ValidationException>()
              .having((e) => '$e', 'text', '$direct')
              .having(
                (e) => e.details,
                'details',
                (direct! as FatooraException).details,
              ),
        ),
      );
    });

    test('reports can be sent between isolates, invoice data cannot', () async {
      final xml = invoiceXml;
      final report = await Isolate.run(() => Xml.validateZatca(xml));
      expect(report.stages, isNotEmpty);
      for (final read in <Object Function()>[
        () => FinalizedInvoice.fromXml(xml).data,
        () => FinalizedInvoice.fromXml(xml).totals,
      ]) {
        await expectLater(Isolate.run(read), throwsA(anything));
      }
    });

    test('native objects work inside other isolates', () async {
      final xml = invoiceXml;
      expect(
        await Isolate.run(() => FinalizedInvoice.fromXml(xml).data.id),
        FinalizedInvoice.fromXml(xml).data.id,
      );
    });
  });

  test('memory stays flat in loops that never yield', () {
    void work(int count) {
      for (var i = 0; i < count; i++) {
        final invoice = FinalizedInvoice.fromXml(invoiceXml);
        final id = invoice.data.id;
        invoice.dispose();
        if (id.isEmpty) fail('no id');
        try {
          Certificate.fromDer([1, 2, 3]);
        } on FatooraException {
          // Its native error must not accumulate.
        }
      }
    }

    work(500);
    final before = ProcessInfo.currentRss;
    work(5000);
    final grown = (ProcessInfo.currentRss - before) / (1024 * 1024);
    printOnFailure('grew $grown MiB');
    // One leaked invoice per round would add well over 40 MiB.
    expect(grown, lessThan(40));
  });
}
