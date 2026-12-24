/// ZATCA e-invoicing: build, sign, validate and submit invoices.
///
/// Signers, keys, certificates, invoices, builders and [ZatcaClient] hold native
/// memory. Call `dispose()` when done with one; it is otherwise released when
/// garbage collected. Every other type needs no cleanup.
///
/// Library failures are thrown as [FatooraException]. Arguments that can never
/// be valid, such as a negative counter, throw [ArgumentError], and using a
/// disposed object throws [StateError].
library;

export 'package:decimal/decimal.dart' show Decimal;

export 'src/facade.dart';
