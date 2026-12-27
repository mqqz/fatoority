part of 'facade.dart';

/// Runs native code, turning a native error into its [FatooraException].
T _native<T>(T Function() action) {
  try {
    return action();
  } on raw.BindingError catch (error, stackTrace) {
    Error.throwWithStackTrace(_exception(error), stackTrace);
  }
}

/// Copies plain data out of a native object, then releases it.
T _copy<N, T>(N native, void Function() dispose, T Function(N) read) {
  try {
    return _native(() => read(native));
  } finally {
    dispose();
  }
}

/// Releases for the native objects that plain values lend to one call.
typedef _Scope = List<void Function()>;

/// [_native] for a call that borrows native objects from plain values.
T _lending<T>(T Function(_Scope scope) action) {
  final _Scope scope = [];
  try {
    return _native(() => action(scope));
  } finally {
    for (final release in scope) {
      release();
    }
  }
}

/// Equality, hash code and text of a class that holds plain data.
mixin _Value {
  String get _name;
  Map<String, Object?> get _fields;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is _Value &&
          other.runtimeType == runtimeType &&
          _equal(_fields, other._fields);

  @override
  int get hashCode => Object.hash(runtimeType, _hash(_fields.values));

  @override
  String toString() {
    final fields = [
      for (final MapEntry(:key, :value) in _fields.entries)
        if (value != null) '$key: $value',
    ];
    return '$_name(${fields.join(', ')})';
  }
}

bool _equal(Object? a, Object? b) => switch ((a, b)) {
  (final List<Object?> a, final List<Object?> b) =>
    a.length == b.length &&
        Iterable<int>.generate(a.length).every((i) => _equal(a[i], b[i])),
  (final Set<Object?> a, final Set<Object?> b) =>
    a.length == b.length && a.containsAll(b),
  (final Map<String, Object?> a, final Map<String, Object?> b) =>
    a.length == b.length && a.keys.every((key) => _equal(a[key], b[key])),
  _ => a == b,
};

int _hash(Object? value) => switch (value) {
  final Set<Object?> set => Object.hashAllUnordered(set),
  final Iterable<Object?> items => Object.hashAll(items.map(_hash)),
  _ => value.hashCode,
};

List<Adjustment> _lineAdjustments(
  raw.InvoiceLineItem item,
  raw.AdjustmentKind kind,
) => List.unmodifiable([
  for (var i = 0; i < item.adjustmentsLen(); i++)
    if (item.adjustmentKind(i) == kind) Adjustment._from(item.adjustment(i)),
]);

FatooraException _exception(raw.BindingError error) {
  try {
    Object? decoded;
    try {
      decoded = jsonDecode(error.detailsJson());
    } on FormatException {
      // Details only add to the code and message.
    }
    final details = decoded is Map<String, Object?>
        ? decoded
        : const <String, Object?>{};
    final message = error.message();
    if (error.issuanceReport() case final report?) {
      return IssuanceValidationException._(
        message,
        findings: _list(
          error.issuanceFindingsLen(),
          (i) => ZatcaFinding._from(error.issuanceFinding(i)!),
        ),
        report: ZatcaValidationReport._from(report),
        details: details,
      );
    }
    return FatooraException.fromCode(error.code(), message, details: details);
  } finally {
    error.dispose();
  }
}

/// Rejects lone surrogates, which UTF-8 encoding would silently replace.
///
/// The value is left out of the error because it may be a secret.
String _text(String value) {
  for (var i = 0; i < value.length; i++) {
    final unit = value.codeUnitAt(i);
    if (unit & 0xF800 != 0xD800) continue;
    final paired =
        unit < 0xDC00 &&
        i + 1 < value.length &&
        value.codeUnitAt(i + 1) & 0xFC00 == 0xDC00;
    if (!paired) {
      throw ArgumentError('Text contains an unpaired UTF-16 surrogate');
    }
    i++;
  }
  return value;
}

String? _optionalText(String? value) => value == null ? null : _text(value);

/// Rejects values that are not bytes, which the native layer would clamp.
List<int> _bytes(List<int> value) {
  if (value is! Uint8List && value.any((byte) => byte < 0 || byte > 255)) {
    throw ArgumentError('Bytes must be between 0 and 255');
  }
  return value;
}

Uint8List _takeBytes(raw.Bytes native) => _copy(
  native,
  native.dispose,
  (bytes) => Uint8List.fromList(bytes.asSlice()),
);

List<Uint8List> _takeBytesList(raw.BytesList native) => _copy(
  native,
  native.dispose,
  (list) => _list(list.len(), (i) => _takeBytes(list.get(i))),
);

List<T> _list<T>(int length, T Function(int) item) =>
    List.unmodifiable(Iterable.generate(length, item));

/// Plain notation; the native parser rejects what it cannot hold exactly.
String _decimalText(Decimal value) => value.toString();

Decimal? _optionalDecimal(String? value) =>
    value == null ? null : Decimal.parse(value);

int _unsigned(int value, int? max, String name) =>
    RangeError.checkValueInInterval(value, 0, max ?? 0x7FFFFFFFFFFFFFFF, name);

/// `YYYY-MM-DDTHH:MM:SSZ`, dropping fractions of a second.
String _timestamp(DateTime value) => '${_seconds(value.toUtc())}Z';

/// Riyadh time as `YYYY-MM-DDTHH:MM:SS`, dropping fractions of a second.
String _riyadhTime(DateTime value) =>
    _seconds(value.toUtc().add(const Duration(hours: 3)));

/// The same moment with the offset of Riyadh. The rules read dates without a
/// zone in the offset of the clock, and a [DateTime] cannot have this one.
String _riyadhInstant(DateTime value) => value
    .toUtc()
    .add(const Duration(hours: 3))
    .toIso8601String()
    .replaceFirst('Z', '+03:00');

String _seconds(DateTime utc) {
  RangeError.checkValueInInterval(utc.year, 0, 9999, 'year');
  return utc.toIso8601String().substring(0, 19);
}

String? _optionalTimestamp(DateTime? value) =>
    value == null ? null : _timestamp(value);

const _flagBits = {
  InvoiceFlag.thirdParty: 1,
  InvoiceFlag.nominal: 2,
  InvoiceFlag.export: 4,
  InvoiceFlag.summary: 8,
  InvoiceFlag.selfBilled: 16,
};

int _flagsToBits(Set<InvoiceFlag> flags) =>
    flags.fold(0, (bits, flag) => bits | _flagBits[flag]!);

Set<InvoiceFlag> _flagsFromBits(int bits) => Set.unmodifiable({
  for (final MapEntry(key: flag, value: bit) in _flagBits.entries)
    if (bits & bit != 0) flag,
});

const _maxTimeoutMs = 0xFFFFFFFF;

/// Whole milliseconds, rounded up, within the range every binding accepts.
Duration? _checkedTimeout(Duration? timeout, [String name = 'timeout']) {
  if (timeout == null) return null;
  final ms = (timeout.inMicroseconds / Duration.microsecondsPerMillisecond)
      .ceil();
  if (timeout <= Duration.zero || ms > _maxTimeoutMs) {
    throw ArgumentError.value(
      timeout,
      name,
      'must be positive and at most $_maxTimeoutMs milliseconds',
    );
  }
  return Duration(milliseconds: ms);
}
