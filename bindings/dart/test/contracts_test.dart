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

Matcher throwsUsed(String type, String how) => throwsA(
  isStateError.having(
    (e) => e.message,
    'message',
    'This $type was already $how',
  ),
);

Future<void> _checkBeforeIssuing(
  String xml,
  int previousCounter,
  String previousHash,
) => Isolate.run(() {
  final invoice = SignedInvoice.fromXml(xml);
  final position = ChainPosition.after(previousCounter, previousHash);
  invoice.validateForIssuance(position).dispose();
  invoice.dispose();
});

/// An answer that the application stored: its status and its whole body.
ZatcaHttpResponse answered(int status, List<int> body) =>
    ZatcaHttpResponse(status: status, headers: const {}, body: body);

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

  test('a response and its exception agree on sending the invoice again', () {
    const unclear = '{"validationResults":{}}';
    for (final (operation, status, body, expected) in [
      (
        InvoiceOperation.reporting,
        200,
        '{"validationResults":{"status":"PASS"},"reportingStatus":"REPORTED"}',
        false,
      ),
      (InvoiceOperation.reporting, 200, unclear, true),
      (InvoiceOperation.clearance, 200, unclear, true),
      (InvoiceOperation.compliance, 200, unclear, false),
      (InvoiceOperation.reporting, 200, '<html>', true),
      (InvoiceOperation.reporting, 503, '', true),
      (InvoiceOperation.reporting, 400, '', false),
      (InvoiceOperation.standardReporting, 409, '', false),
    ]) {
      final reason = '$operation $status $body';
      try {
        final response = ValidationResponse.decodeResponse(
          operation,
          answered(status, utf8.encode(body)),
        );
        expect(response.shouldResendToConfirm, expected, reason: reason);
        response.ensureAccepted();
        expect(expected, isFalse, reason: reason);
      } on FatooraException catch (error) {
        expect(error.shouldResendToConfirm, expected, reason: reason);
      }
    }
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
      // Issue 201: the amount with VAT, as the XML states it.
      expect(item.grossAmount, d('24.15'));
      expect(item.hasVatRate, isTrue);
      const precise = '1234.567890123456789';
      expect(lineItem(quantity: precise).quantity.toString(), precise);
      expect(Adjustment.amount(d('1e3')).value, d('1000'));
      final share = Adjustment.percentOf(base: d('200'), percent: d('10'));
      expect((share.baseAmount, share.percentage), (d('200'), d('10')));
      expect(share.reason, isNull);
      expect(share.withReason(reason: 'Sale', reasonCode: '95').reason, 'Sale');
    });

    test('invalid calculations fail when they are created', () {
      final share = Adjustment.percentOf(base: d('200'), percent: d('10'));
      expect(share.suppliedAmount(d('20')), share);
      expect(
        () => share.suppliedAmount(d('21')),
        throwsNative<ValidationException>(),
      );
      expect(
        () => Adjustment.amount(d('-1')),
        throwsNative<ValidationException>(),
      );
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
          // Written in Riyadh time, whatever the offset of the value.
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
          ..addNote('First', language: 'en')
          ..addNote('ثانية', language: 'ar')
          ..addItem(lineItem())
          ..addAllowance(
            Adjustment.amount(d('1')).withReason(reason: 'Discount'),
            VatCategory.standard,
            d('15'),
          );

    test('prepayment lines are added up and a given total is checked', () {
      final original = OriginalInvoiceRef(
        'PRE-1001',
        issueDate: '2026-10-25',
        issueTime: '09:00:00',
      );
      VatBreakdown paid(VatCategory category, String rate, String tax) =>
          VatBreakdown(
            category: category,
            rate: d(rate),
            taxableAmount: d('5'),
            taxAmount: d(tax),
          );
      final standard = paid(VatCategory.standard, '15', '0.75');
      final mixed = InvoiceLineItem.prepayment(
        'First advance',
        original,
        standard,
      ).withTaxSubtotal(paid(VatCategory.zero, '0', '0'));
      final second = InvoiceLineItem.prepayment(
        'Second advance',
        original,
        standard,
      );
      expect(second.documentReferences.single.documentTypeCode, '386');
      InvoiceBuilder invoice() => builder()
        ..addItem(mixed)
        ..addItem(second);
      final totals = invoice().build().totals;
      expect(totals.prepaidAmount, d('16.5'));
      expect(totals.payableAmount, totals.taxInclusive - d('16.5'));
      final stated = invoice()..setPrepaidAmount(d('16.5'));
      expect(stated.build().totals.payableAmount, totals.payableAmount);
      for (final wrong in ['0', '16.49']) {
        expect(
          (invoice()..setPrepaidAmount(d(wrong))).build,
          throwsNative<ValidationException>('PrepaidAmount'),
        );
      }
    });

    test('a chain position holds the counter and the previous hash', () {
      final signer = InvoiceSigner.fromDer(
        certDer: certificateDer,
        keyDer: privateKeyDer,
      );
      final signed = SignedInvoice.fromXml(signer.signXml(standardXml));
      final counter = signed.data.invoiceCounter;
      final first = ChainPosition.first();
      expect(first.invoiceCounter, 1);
      expect(first.previousInvoiceHash, signed.data.previousInvoiceHash);
      final next = ChainPosition.afterInvoice(signed);
      expect(next.invoiceCounter, counter + 1);
      expect(next.previousInvoiceHash, signed.invoiceHash);
      final stored = ChainPosition.after(counter, signed.invoiceHash);
      expect(stored.invoiceCounter, next.invoiceCounter);
      expect(
        () => signed.ensureChainPosition(first),
        throwsNative<ValidationException>('InvoiceCounter'),
      );
      expect(
        () => ChainPosition.after(0, signed.invoiceHash),
        throwsNative<ValidationException>(),
      );
      expect(
        () => ChainPosition.after(1, first.previousInvoiceHash),
        throwsNative<ValidationException>(),
      );
      expect(
        () => ChainPosition.after(-1, signed.invoiceHash),
        throwsRangeError,
      );
      final beyondDart = ChainPosition.after(
        0x7FFFFFFFFFFFFFFF,
        signed.invoiceHash,
      );
      expect(() => beyondDart.invoiceCounter, throwsStateError);

      final other = builder()..setChainPosition(next);
      expect(other.build, throwsNative<ValidationException>('Mismatch'));
      final same =
          (builder()
                ..setInvoiceCounter(next.invoiceCounter)
                ..setPreviousInvoiceHash(next.previousInvoiceHash)
                ..setChainPosition(next))
              .build();
      same.ensureChainPosition(next);
      same.dispose();
      signed.dispose();
      signer.dispose();
    });

    test('validation for issuance gives evidence or every finding', () async {
      final signed = SignedInvoice.fromXml(issuedXml);
      final first = ChainPosition.first();
      final time = DateTime.utc(2026, 9, 23, 9);
      final validated = signed.validateForIssuance(first, evaluatedAt: time);
      final invoice = validated.invoice();
      expect(invoice.xml, issuedXml);
      final report = validated.report;
      expect(report.outcome, IssuanceOutcome.passed);
      expect(report.profileReport.isValid, isTrue);
      expect(report.profileReport.evaluatedAt, time);
      expect(report.toJson()['outcome'], 'passed');
      expect(report.toJson()['profile_report'], report.profileReport.toJson());
      // The certificate ends half a second before.
      expect(
        () => signed.validateForIssuance(
          first,
          evaluatedAt: DateTime.utc(2029, 1, 9, 9, 19, 30, 500),
        ),
        throwsA(isA<IssuanceValidationException>()),
      );
      expect(validated.warnings, isNotEmpty);
      expect(validated.warnings.map((warning) => warning.severity).toSet(), {
        Severity.warning,
      });
      validated.dispose();
      invoice.dispose();
      final now = signed.validateForIssuance(first);
      expect(
        now.report.profileReport.evaluatedAt.difference(DateTime.now()).abs(),
        lessThan(const Duration(minutes: 1)),
      );
      now.dispose();

      final next = ChainPosition.afterInvoice(signed);
      final refused = throwsA(
        isA<IssuanceValidationException>()
            .having((e) => e, 'base class', isA<ValidationException>())
            .having((e) => '$e', 'text', startsWith('IssuanceValidation'))
            .having((e) => e.details['type'], 'type', 'issuance_validation')
            .having(
              (e) => e.report.outcome,
              'outcome',
              IssuanceOutcome.rejected,
            )
            .having((e) => e.report.toJson()['outcome'], 'stored', 'rejected')
            .having(
              (e) => (e.details['report'] as Map)['outcome'],
              'outcome in the details',
              'rejected',
            )
            .having(
              (e) => e.report.additionalFindings.map((f) => f.code),
              'additional findings',
              ['ICV_MISMATCH'],
            )
            .having(
              (e) => [
                for (final finding in e.findings)
                  if (finding.severity == Severity.error) finding.code,
              ],
              'errors',
              ['PIH_MISMATCH', 'ICV_MISMATCH'],
            ),
      );
      expect(
        () => signed.validateForIssuance(next, evaluatedAt: time),
        refused,
      );
      // As the documentation shows it for a user interface.
      await expectLater(
        _checkBeforeIssuing(signed.xml, 1, signed.invoiceHash),
        refused,
      );
      signed.dispose();
      expect(() => signed.validateForIssuance(first), throwsStateError);
    });

    test('issued after midnight in Riyadh is not in the future', () {
      final xml = builder().build().xml;
      bool future(DateTime evaluatedAt) =>
          Xml.validateZatca(xml, evaluatedAt: evaluatedAt).stages
              .expand((stage) => stage.findings)
              .any((finding) => finding.code == 'BR-KSA-04');
      // The invoice is from 02:30 on 1 March in Riyadh.
      expect(future(DateTime.utc(2024, 2, 29, 23, 31)), isFalse);
      expect(future(DateTime.utc(2024, 2, 29, 20, 59)), isTrue);
    });

    test('builds and reads back as plain data', () {
      final invoice = builder().build();
      final data = invoice.data;
      final totals = invoice.totals;
      invoice.dispose();
      expect(data.id, 'INV-1');
      expect(data.issueDateTime, DateTime.utc(2024, 2, 29, 23, 30, 15));
      expect(data.issueDate, '2024-03-01');
      expect(data.issueTime, '02:30:15');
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
      expect(() => empty.setId('again'), throwsUsed('InvoiceBuilder', 'built'));
      empty.dispose();
      empty.dispose();
      expect(() => empty.setId('again'), throwsStateError);
    });
  });

  group('values', () {
    test('are equal when their contents are', () {
      expect(address(), address());
      expect(address().hashCode, address().hashCode);
      expect({address(), address()}, hasLength(1));
      expect(PaymentMeans('10'), isNot(PaymentMeans('42')));
      expect(TaxExemption(), isNot(OriginalInvoiceRef('INV-0')));
      expect(lineItem(), lineItem());
      expect(lineItem(), isNot(lineItem(quantity: '3')));
      FinalizedInvoice parse() => FinalizedInvoice.fromXml(invoiceXml);
      expect(parse().data, parse().data);
      expect(parse().data.hashCode, parse().data.hashCode);
      expect(parse().totals, parse().totals);
    });

    test('print their contents', () {
      expect(
        OriginalInvoiceRef('INV-0', issueDate: '2024-01-31').toString(),
        'OriginalInvoiceRef(id: INV-0, issueDate: 2024-01-31)',
      );
      expect('${lineItem()}', contains('quantity: 2, '));
      expect(
        '${FinalizedInvoice.fromXml(invoiceXml).data}',
        contains('seller: Party('),
      );
    });

    test('parsed values can be added to a new invoice unchanged', () {
      final data = FinalizedInvoice.fromXml(invoiceXml).data;
      final builder = InvoiceBuilder(data.invoiceTypeKind, data.invoiceSubType)
        ..setId(data.id)
        ..setUuid(data.uuid)
        ..setIssueDateTime(data.issueDateTime)
        ..setCurrency(data.currency)
        ..setPreviousInvoiceHash(data.previousInvoiceHash)
        ..setInvoiceCounter(data.invoiceCounter)
        ..setSeller(
          name: data.seller.name,
          vatId: data.seller.vatId!,
          address: data.seller.address!,
        );
      data.lineItems.forEach(builder.addItem);
      data.paymentMeans.forEach(builder.addPaymentMeans);
      data.adjustments.forEach(builder.addAdjustment);
      final rebuilt = builder.build();
      expect(rebuilt.data.lineItems, data.lineItems);
      expect(rebuilt.data.adjustments, data.adjustments);
      expect(rebuilt.data.paymentMeans, data.paymentMeans);
      expect(rebuilt.data.seller.address, data.seller.address);
    });
  });

  group('signing', () {
    test('signing at a time uses that time', () {
      // Issue 164: the caller gives the time, so two signings are the same.
      final signer = newSigner();
      final at = DateTime.utc(2026, 12, 23, 9);
      final signed = signer.signXmlAt(invoiceXml, at);
      expect(signed, contains('2026-12-23T09:00:00'));
      expect(signer.signXmlAt(invoiceXml, at.toLocal()), signed);
      expect(
        signer.signXmlAt(invoiceXml, at.add(const Duration(seconds: 1))),
        isNot(signed),
      );
      final invoice = FinalizedInvoice.fromXml(invoiceXml);
      final certificate = signer.certificate();
      final prehash = invoice.beginSigningAt(certificate, at).prehash;
      expect(Xml.beginSigningAt(invoice.xml, certificate, at).prehash, prehash);
      expect(signer.signAt(invoice, at).signingTime, '2026-12-23T09:00:00');
      // It used up the invoice, like sign.
      expect(() => signer.signAt(invoice, at), throwsStateError);
      // The invoice states whole seconds, but the certificate is checked at the exact time.
      expect(
        signer.signXmlAt(
          invoiceXml,
          at.add(const Duration(microseconds: 999999)),
        ),
        signed,
      );
      final end = DateTime.utc(2029, 1, 9, 9, 19, 30);
      final late = end.add(const Duration(microseconds: 1));
      expect(
        signer.signXmlAt(invoiceXml, end),
        contains('2029-01-09T09:19:30'),
      );
      for (final sign in [
        () => signer.signXmlAt(invoiceXml, late),
        () => signer.signAt(FinalizedInvoice.fromXml(invoiceXml), late),
        () => FinalizedInvoice.fromXml(
          invoiceXml,
        ).beginSigningAt(certificate, late),
        () => Xml.beginSigningAt(invoiceXml, certificate, late),
      ]) {
        expect(sign, throwsA(isA<InvalidInputException>()));
      }
      // The certificate is not valid then.
      expect(
        () => signer.signXmlAt(invoiceXml, DateTime.utc(1999)),
        throwsA(isA<FatooraException>()),
      );
    });

    test('a signed invoice cannot be signed again', () {
      final invoice = FinalizedInvoice.fromXml(invoiceXml);
      final signer = newSigner();
      final released = newSigner()..dispose();
      // The signer failed before it used the invoice.
      expect(() => released.sign(invoice), throwsStateError);
      final before = DateTime.now().toUtc();
      final signed = signer.sign(invoice);
      expect(signed.computeInvoiceHash(), signed.invoiceHash);
      // The XML states 12:30 without a time zone, which means Saudi time.
      expect(signed.data.issueDateTime, DateTime.utc(2024, 1, 1, 9, 30));
      // The time of signing in UTC, and not the issue time.
      final signingTime = DateTime.parse('${signed.signingTime}Z');
      expect(
        signingTime.difference(before).abs(),
        lessThan(const Duration(minutes: 5)),
      );
      expect(
        signed.serialNumber,
        Certificate.fromDer(certificateDer).serialNumber,
      );
      expect(
        () => signer.sign(invoice),
        throwsUsed('FinalizedInvoice', 'signed'),
      );
      expect(() => invoice.xml, throwsUsed('FinalizedInvoice', 'signed'));
      invoice.dispose();
    });

    test('the submission JSON restores the exact invoice', () {
      final stored = jsonDecode(storedSubmission) as Map<String, dynamic>;
      final signed = SignedInvoice.fromSubmissionJson(storedSubmission);
      expect(
        signed.xml,
        utf8.decode(base64Decode(stored['invoice'] as String)),
      );
      expect(signed.invoiceHash, stored['invoiceHash']);
      final json = signed.toSubmissionJson();
      expect(jsonDecode(json), stored);
      expect(SignedInvoice.fromXml(signed.xml).toSubmissionJson(), json);
      expect(
        () => SignedInvoice.fromSubmissionJson(
          jsonEncode({...stored, 'uuid': 'other'}),
        ),
        throwsA(
          isA<InvalidInputException>().having((e) => e.details, 'details', {
            'type': 'submission_json',
            'reason': 'uuid_mismatch',
          }),
        ),
      );
    });

    test('stored and computed invoice hashes agree', () {
      final unsignedHash = Xml.computeInvoiceHash(invoiceXml);
      final finalized = FinalizedInvoice.fromXml(invoiceXml);
      expect(
        finalized.computeInvoiceHash(),
        Xml.computeInvoiceHash(finalized.xml),
      );
      finalized.dispose();
      final xml = newSigner().signXml(invoiceXml);
      final signed = SignedInvoice.fromXml(xml);
      // Signing does not change the hash.
      expect(signed.invoiceHash, unsignedHash);
      expect(signed.computeInvoiceHash(), unsignedHash);
      expect(Xml.computeInvoiceHash(xml), unsignedHash);
      // Computing does not verify the stored hash; reading does.
      final changed = xml.replaceAll(signed.data.id, 'CHANGED');
      expect(Xml.computeInvoiceHash(changed), isNot(unsignedHash));
      expect(
        () => SignedInvoice.fromXml(changed),
        throwsA(isA<FatooraException>()),
      );
      // The former names keep working. Dart 3.10 also reports them here.
      // ignore: deprecated_member_use_from_same_package
      expect([signed.hash, signed.signedHash], [unsignedHash, unsignedHash]);
      // ignore: deprecated_member_use_from_same_package
      expect(Xml.hash(xml), unsignedHash);
    });

    test('matches the official SDK hash', () {
      expect(
        Xml.computeInvoiceHash(invoiceXml),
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
      // Two signings differ only in the time. The QR code has the hash,
      // signature and key.
      expect(pending.finishDer(signature).qrCode, software.qrCode);
      expect(pendingXml.prehash, pending.prehash);
      expect(
        SignedInvoice.fromXml(pendingXml.finishDer(signature)).qrCode,
        software.qrCode,
      );
      expect(
        () => pendingXml.finishDer(signature),
        throwsUsed('PendingXmlSignature', 'finished'),
      );
      final prehash = pending.prehash;
      pending.dispose();
      expect(prehash, hasLength(32));
      expect(prehash, pendingXml.prehash);
    });

    test('credentials give the certificate of their token', () {
      const environment = Environment.nonProduction;
      for (final certificate in [
        ComplianceCsid(
          environment: environment,
          binarySecurityToken: securityToken,
          secret: 'secret',
        ).certificate(),
        ProductionCsid(
          environment: environment,
          binarySecurityToken: securityToken,
          secret: 'secret',
        ).certificate(),
        Certificate.fromBinarySecurityToken(securityToken),
      ]) {
        expect(certificate.toDer(), certificateDer);
      }
      expect(
        ProductionCsid(
          environment: environment,
          binarySecurityToken: 'opaque',
          secret: 'secret',
        ).certificate,
        throwsA(
          isA<InvalidInputException>()
              .having((e) => e.details['reason'], 'reason', 'invalid_base64')
              .having((e) => e.message, 'message', isNot(contains('opaque'))),
        ),
      );
    });

    test('a certificate gives a public key that outlives it', () {
      final certificate = Certificate.fromDer(certificateDer);
      final key = certificate.publicKey();
      certificate.dispose();
      expect(key.toSec1(), uncompressedPublicKey());
      for (final readBack in [
        PublicKey.fromSpkiDer(key.toSpkiDer()),
        PublicKey.fromSpkiPem(key.toSpkiPem()),
        PublicKey.fromSec1(key.toSec1()),
      ]) {
        expect(readBack.toSpkiDer(), key.toSpkiDer());
      }
      expect(signedInvoice().publicKey, base64.encode(key.toSpkiDer()));
      expect(
        Certificate.fromPem(p256CertificatePem).publicKey,
        throwsNative<InvalidInputException>('secp256k1'),
      );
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
        throwsUsed('PendingInvoiceSignature', 'finished'),
      );
    });

    test('creates CSRs for keys in memory and elsewhere', () {
      final properties = CsrProperties.parse(csrProperties);
      final csr = properties.build(
        SigningKey.generate(),
        Environment.nonProduction,
      );
      expect(Csr.fromDer(csr.toDer()).subject, csr.subject);
      expect(Csr.fromPem(csr.toPem()).toDer(), csr.toDer());
      expect(
        () => Csr.fromPem('no PEM'),
        throwsNative<InvalidInputException>(),
      );
      expect(csr.toPem(), contains('CERTIFICATE REQUEST'));
      // A saved request and a saved key show that they belong together.
      final key = SigningKey.generate();
      final request = properties.build(key, Environment.nonProduction);
      final saved = Csr.fromPem(request.toPem());
      saved.verify();
      expect(
        saved.publicKey().toSpkiDer(),
        SigningKey.fromPem(key.toPem()).publicKey().toSpkiDer(),
      );
      expect(
        saved.publicKey().toSpkiDer(),
        isNot(SigningKey.generate().publicKey().toSpkiDer()),
      );
      // One changed letter of the organization: it is read, and does not verify.
      final der = request.toDer();
      final at = latin1.decode(der).indexOf('Maximum');
      expect(at, greaterThan(0));
      der[at + 1] = 'i'.codeUnitAt(0);
      final changed = Csr.fromDer(der);
      expect(changed.publicKey().toSpkiDer(), key.publicKey().toSpkiDer());
      expect(changed.verify, throwsNative<InvalidInputException>());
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

    test('plain values can be sent and still used', () async {
      final xml = invoiceXml;
      final local = FinalizedInvoice.fromXml(xml);
      final (data, totals, report) = await Isolate.run(() {
        final invoice = FinalizedInvoice.fromXml(xml);
        return (invoice.data, invoice.totals, Xml.validateZatca(xml));
      });
      expect(data, local.data);
      expect(totals, local.totals);
      expect(report.stages, isNotEmpty);
      // Values from another isolate are still valid builder inputs.
      final item = data.lineItems.first;
      final copy = item.withMetadata(TaxExemption(), id: '9');
      expect(copy.id, '9');
      expect(copy.totalAmount, item.totalAmount);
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

    // The resident size covers the whole process, so dart_test.yaml runs the test
    // files one at a time. Collections move a batch or two; a leak grows them all.
    work(500);
    final growth = <double>[];
    for (var batch = 0; batch < 5; batch++) {
      final before = ProcessInfo.currentRss;
      work(2000);
      growth.add((ProcessInfo.currentRss - before) / (1024 * 1024));
    }
    printOnFailure('grew $growth MiB');
    growth.sort();
    // One leaked invoice per round would add about 15 MiB to every batch.
    expect(growth[2], lessThan(5));
  });
}
