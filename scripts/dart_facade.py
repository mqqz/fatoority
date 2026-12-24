"""Build the public Dart classes (lib/src/facade.g.dart) from the raw bindings.

Used by generate_dart.py. Handles, byte buffers and decimal strings of the raw
API become plain Dart types. Anything the tables below do not cover stops the
generator, so a bridge change cannot silently reach or miss the public API.
"""
import re

import generate_kotlin

# Objects the caller releases with dispose().
RESOURCES = {
    "Certificate", "FinalizedInvoice", "InvoiceBuilder", "InvoiceSigner", "LineItemBuilder",
    "PendingCsrSignature", "PendingInvoiceSignature", "PendingXmlSignature", "SignedInvoice",
    "SigningKey",
}
# Small immutable inputs. They keep a native object that needs no explicit release.
VALUES = {
    "Address", "Adjustment", "AllowanceCharge", "ComplianceCsid", "Csr", "CsrProperties",
    "InvoiceLineItem", "OriginalInvoiceRef", "PaymentMeans", "ProductionCsid", "PublicKey",
    "TaxExemption", "VatBreakdown",
}
# Results copied into plain Dart objects.
SNAPSHOTS = {
    "InvoiceData", "InvoiceNote", "InvoiceTotals", "OtherId", "Party", "ValidationMessage",
    "ValidationResults", "ZatcaFinding", "ZatcaRuleSource", "ZatcaStageReport",
    "ZatcaValidationReport",
}
# Written by hand in lib/src, or converted to a Dart type.
HANDWRITTEN = {
    "BindingError", "Bytes", "BytesList", "ComplianceRequest", "Config", "InvoiceRequest",
    "ProductionRequest", "ValidationResponse", "VatId", "Xml", "ZatcaClient",
}
HANDWRITTEN_SNAPSHOTS = {"ValidationResponse"}

# Raw members left out, with the reason.
OMITTED = {
    ("Address", "withProvince"): "an Address() argument",
    ("InvoiceBuilder", "newWithReference"): "an InvoiceBuilder() argument",
    ("InvoiceData", "note"): "notes.first",
    ("InvoiceData", "originalInvoiceRef"): "billingReferences.first",
    ("InvoiceFlag", "bit"): "flags are a Set<InvoiceFlag>",
    ("InvoiceLineItem", "adjustment"): "allowances and charges",
    ("InvoiceLineItem", "adjustmentKind"): "allowances and charges",
    ("InvoiceLineItem", "adjustmentsLen"): "allowances and charges",
    ("Party", "otherId"): "identifiers.first",
    ("PaymentMeans", "instructionNote"): "instructionNotes.first",
    ("SignedInvoice", "intoXml"): "xml, without consuming the invoice",
}
# Public names, where the raw one does not read well in Dart.
RENAMED = {
    ("ComplianceCsid", "env"): "environment",
    ("Csr", "subjectString"): "subject",
    ("CsrProperties", "fromStr"): "parse",
    ("InvoiceBuilder", "setIssueDatetime"): "setIssueDateTime",
    ("InvoiceData", "issueDatetime"): "issueDateTime",
    ("ProductionCsid", "env"): "environment",
    ("ValidationResults", "error"): "errors",
    ("ValidationResults", "info"): "infos",
    ("ValidationResults", "warning"): "warnings",
}
RENAMED_ARGUMENTS = {
    ("Adjustment", "withReason", "code"): "reasonCode",
    ("ComplianceCsid", "new_", "token"): "binarySecurityToken",
    ("CsrProperties", "beginSigning", "env"): "environment",
    ("CsrProperties", "build", "env"): "environment",
    ("FinalizedInvoice", "fromFile", "value"): "path",
    ("FinalizedInvoice", "fromXml", "value"): "xml",
    ("InvoiceBuilder", "addAllowance", "value"): "allowance",
    ("InvoiceBuilder", "addCharge", "value"): "charge",
    ("InvoiceLineItem", "new_", "rate"): "vatRate",
    ("OriginalInvoiceRef", "new_", "date"): "issueDate",
    ("OriginalInvoiceRef", "new_", "time"): "issueTime",
    ("OriginalInvoiceRef", "new_", "typeCode"): "documentTypeCode",
    ("ProductionCsid", "new_", "token"): "binarySecurityToken",
    ("SignedInvoice", "fromFile", "value"): "path",
    ("SignedInvoice", "fromXml", "value"): "xml",
    ("TaxExemption", "new_", "code"): "reasonCode",
}
# Zero-argument members that stay methods: conversions, actions and new native objects.
METHODS = {
    ("Certificate", "toDer"), ("Certificate", "toPem"), ("Csr", "toBase64"), ("Csr", "toDer"),
    ("Csr", "toPem"), ("Csr", "toPemBase64"),
    ("InvoiceBuilder", "build"), ("InvoiceSigner", "certificate"), ("LineItemBuilder", "build"),
    ("AllowanceCharge", "omitVatRate"), ("VatBreakdown", "omitVatRate"),
    ("SignedInvoice", "toXmlBase64"), ("SigningKey", "toDer"), ("SigningKey", "toPem"),
}
# Every integer argument, with its largest accepted value (None: 2^63 - 1).
INTEGERS = {
    ("AllowanceCharge", "withTaxCategoryCount", "count"): None,
    ("InvoiceBuilder", "setInvoiceCounter", "value"): None,
}
FLAGS = {("InvoiceBuilder", "setFlags", "value"), ("InvoiceData", "flags")}
DATE_TIMES = {
    ("Certificate", "notAfter"), ("Certificate", "notBefore"),
    ("InvoiceBuilder", "setIssueDatetime", "value"), ("InvoiceData", "issueDatetime"),
    ("ZatcaValidationReport", "evaluatedAt"),
}
# Exemptions only apply to some VAT categories, so these take one optionally.
OPTIONAL_EXEMPTIONS = {
    ("AllowanceCharge", "new_"), ("InvoiceBuilder", "addAllowance"),
    ("InvoiceBuilder", "addCharge"), ("VatBreakdown", "new_"),
}
# Named like its sibling methods, though its own arguments could be positional.
NAMED = {("InvoiceBuilder", "setBuyer")}

# Replacement members: (class, raw method) -> Dart source.
CUSTOM = {
    ("InvoiceBuilder", "new_"): """\
/// Starts an invoice.
///
/// A credit or debit note needs [originalInvoice], the invoice it corrects,
/// and a [reason]. Both throw an [ArgumentError] for any other [kind].
factory InvoiceBuilder(
  InvoiceTypeKind kind,
  InvoiceSubType subtype, {
  OriginalInvoiceRef? originalInvoice,
  String? reason,
}) {
  final isNote = kind == InvoiceTypeKind.creditNote || kind == InvoiceTypeKind.debitNote;
  if (!isNote && (originalInvoice != null || reason != null)) {
    throw ArgumentError('Only credit and debit notes have an original invoice and a reason');
  }
  final builder = InvoiceBuilder._(_native(() => raw.InvoiceBuilder.new_(raw.InvoiceTypeKind.values[kind.index], raw.InvoiceSubType.values[subtype.index], reason: _optionalText(reason))));
  if (originalInvoice != null) builder.addBillingReference(originalInvoice);
  return builder;
}""",
    ("Address", "new_"): """\
/// Creates a postal address.
factory Address({
  required String countryCode,
  required String city,
  required String street,
  required String buildingNumber,
  required String postalCode,
  String? additionalStreet,
  String? additionalNumber,
  String? district,
  String? province,
}) {
  final address = _native(() => raw.Address.new_(_text(countryCode), _text(city), _text(street), _text(buildingNumber), _text(postalCode), additionalStreet: _optionalText(additionalStreet), additionalNumber: _optionalText(additionalNumber), district: _optionalText(district)));
  if (province == null) return Address._(address);
  return Address._(_copy(address, address.dispose, (native) => native.withProvince(_text(province))));
}""",
}
# Extra members per class.
EXTRA = {
    "InvoiceLineItem": ["""\
/// Discounts on this line.
late final List<Adjustment> allowances = _adjustments(raw.AdjustmentKind.allowance);""", """\
/// Charges on this line.
late final List<Adjustment> charges = _adjustments(raw.AdjustmentKind.charge);""", """\
List<Adjustment> _adjustments(raw.AdjustmentKind kind) => _native(() => List.unmodifiable([
  for (var i = 0; i < _raw.adjustmentsLen(); i++)
    if (_raw.adjustmentKind(i) == kind) Adjustment._(_raw.adjustment(i)),
]));"""],
}
# Snapshot fields that need their own source: (field declarations, initializer).
SNAPSHOT_CUSTOM = {
    ("InvoiceData", "invoiceCounter"): ("""\
final int _invoiceCounter;

/// The invoice counter value (ICV).
///
/// Throws a [StateError] if the invoice has one above 2^63 - 1, the largest
/// Dart integer.
int get invoiceCounter => _invoiceCounter >= 0
    ? _invoiceCounter
    : throw StateError('The invoice counter does not fit a Dart int');""",
        "_invoiceCounter = native.invoiceCounter()"),
    ("ZatcaValidationReport", "toJson"): ("""\
final String _json;

/// The report in the library's stable JSON form.
Map<String, Object?> toJson() => jsonDecode(_json) as Map<String, Object?>;""",
        "_json = native.toJson()"),
}
# Replacements for documentation written for the raw API.
DOCS = {
    ("InvoiceBuilder", None): """\
Builds an invoice step by step.

Setters return nothing; chain them with cascades (`..`). [build] consumes the
builder, even when it fails. Later calls then throw an [InvalidInputException].""",
} | {(c, None): what + """, still valid after the invoice is disposed.

It holds native values, so it cannot be sent to another isolate; send the
invoice XML instead.""" for c, what in {
    "InvoiceData": "The contents of an invoice", "InvoiceTotals": "The totals of an invoice",
}.items()} | {
    ("InvoiceBuilder", "setIssueDatetime"): "Sets the issue time, stored in UTC without fractions of a second.",
    ("InvoiceBuilder", "setFlags"): "Sets the invoice flags, replacing any set earlier.",
    ("InvoiceBuilder", "setInvoiceCounter"): "Sets the invoice counter value (ICV).",
    ("InvoiceBuilder", "addAllowance"): "Adds a document-level allowance (discount).",
    ("InvoiceBuilder", "addCharge"): "Adds a document-level charge.",
    ("InvoiceFlag", None): "Characteristics of an invoice.",
    ("LineItemBuilder", None): """\
Builds a line item from explicit values, for amounts [InvoiceLineItem.new] would calculate.

[build] consumes the builder, even when it fails.""",
    ("Certificate", "notBefore"): "Start of the validity period.",
    ("Certificate", "notAfter"): "End of the validity period, inclusive.",
    ("CsrProperties", "fromStr"): "Parses `csr.*` properties text.",
    ("CsrProperties", "fromFile"): "Loads a `csr.*` properties file.",
    ("PendingInvoiceSignature", None): "An invoice prepared for an external signer. Sign [prehash] as it is, then finish.",
    ("PendingXmlSignature", None): "Invoice XML prepared for an external signer. Sign [prehash] as it is, then finish.",
    ("PendingCsrSignature", None): "A CSR prepared for an external signer. Sign [prehash] as it is, then finish.",
    ("SignedInvoice", "zatcaKeySignature"): "ZATCA's signature of the signing certificate in Base64, or null when absent.",
    ("ZatcaStageReport", "evaluatedAssertions"): "Rules whose selected contexts were all evaluated.",
    ("ZatcaValidationReport", "evaluatedAt"): "The time used for time-dependent rules.",
}
DOCS |= {(c, None): """\
%s of a ZATCA response.

[unknown] is a value this version does not recognize; its text is in the
matching `Raw` property.""" % what for c, what in {
    "ReportingStatus": "The `reportingStatus`", "ClearanceStatus": "The `clearanceStatus`",
    "ValidationStatus": "The status of the checks, or of one message,",
    "MessageType": "The type of one validation message",
}.items()}
DOCS |= {(c, None): text for c, text in {
    "InvoiceTypeKind": "Kind of invoice document (UNCL1001 type code).",
    "InvoiceSubType": "Standard (B2B, cleared) or simplified (B2C, reported) invoice.",
    "VatCategory": "VAT category of a line, breakdown or document-level adjustment.",
}.items()}

MEMBER = re.compile(r"^  (static )?([A-Za-z][\w.<>?]*) (\w+)\((.*)\) \{$", re.M)


def fail(message):
    raise SystemExit(f"scripts/dart_facade.py: {message}")


def raw_doc(source, position):
    lines = []
    for line in reversed(source[:position].splitlines()):
        if not line.strip().startswith("///"):
            break
        lines.append(line.strip()[3:].strip())
    text = "\n".join(reversed(lines))
    return text.replace("Throws [BindingError] on failure.", "").strip()


def comment(text):
    if "::" in text or "BindingError" in text:
        fail(f"documentation is written for another language; add it to DOCS: {text!r}")
    # The bridge documents members by their Rust names.
    text = re.sub(r"`([a-z]+(?:_[a-z]+)+)`", lambda m: f"`{generate_kotlin.camel(m[1])}`", text)
    return "".join(("/// " + line).rstrip() + "\n" for line in text.splitlines()) if text else ""


def parameters(text):
    """Split a raw parameter list into (type, name, passed by name) tuples."""
    result = []
    for part, named in re.findall(r"((?:[\w.<>?]+ \w+(?:, )?)+)([}\]])?", text):
        for item in part.rstrip(", ").split(", "):
            kind, name = item.rsplit(" ", 1)
            result.append((kind, name, named == "}"))
    return result


class Facade:
    def __init__(self, sources):
        self.classes, self.enums = {}, {}
        for path, source in sorted(sources.items()):
            if m := re.search(r"^final class (\w+) implements ffi\.Finalizable", source, re.M):
                self.classes[m[1]] = source
            elif m := re.search(r"^enum (\w+) \{", source, re.M):
                self.enums[m[1]] = source
        known = RESOURCES | VALUES | SNAPSHOTS | HANDWRITTEN
        if known != self.classes.keys():
            fail(f"classify these classes: {sorted(known ^ self.classes.keys())}")
        self.used = set()

    def look(self, table, *key):
        """Read a table entry and remember it, so unused entries are reported."""
        if key in table:
            self.used.add(key)
            return table[key] if isinstance(table, dict) else True
        return None

    def doc(self, owner, method, source, position):
        text = self.look(DOCS, owner, method)
        return comment(raw_doc(source, position) if text is None else text)

    # Values returned by the native API.
    def returned(self, owner, method, kind, expression):
        nullable = kind.endswith("?")
        base = kind.rstrip("?")
        mark = "?" if nullable else ""

        def convert(result, code):
            if not nullable:
                return result, code(expression)
            return result + "?", f"switch ({expression}) {{ final value? => {code('value')}, null => null }}"

        if method in generate_kotlin.DECIMAL_OUTPUTS.get(owner, ()):
            self.used.add(("decimal", owner, method))
            return ("Decimal?", f"_optionalDecimal({expression})") if nullable else (
                "Decimal", f"Decimal.parse({expression})")
        if self.look(FLAGS, owner, method):
            return "Set<InvoiceFlag>", f"_flagsFromBits({expression})"
        if self.look(DATE_TIMES, owner, method):
            return convert("DateTime", lambda e: f"DateTime.parse({e})")
        if base in self.enums:
            return convert(base, lambda e: f"{base}.values[{e}.index]")
        if base in ("String", "bool", "int", "void"):
            return base + mark, expression
        if base == "core.List<int>":
            return convert("Uint8List", lambda e: f"Uint8List.fromList({e})")
        if base == "Bytes":
            return convert("Uint8List", lambda e: f"_takeBytes({e})")
        if base == "BytesList":
            return convert("List<Uint8List>", lambda e: f"_takeBytesList({e})")
        if base == "VatId":
            return convert("String", lambda e: f"{e}.value()")
        if base in SNAPSHOTS | HANDWRITTEN_SNAPSHOTS:
            return convert(base, lambda e: f"{base}._from({e})")
        if base in RESOURCES | VALUES:
            return convert(base, lambda e: f"{base}._({e})")
        fail(f"no conversion for {owner}.{method} returning {kind}")

    # Arguments passed to the native API.
    def argument(self, owner, method, kind, raw_name):
        name = self.look(RENAMED_ARGUMENTS, owner, method, raw_name) or raw_name
        nullable = kind.endswith("?")
        base = kind.rstrip("?")
        if raw_name in generate_kotlin.DECIMAL_INPUTS.get((owner, method), ()):
            self.used.add(("decimal", owner, method, raw_name))
            if nullable:
                fail(f"optional decimal {owner}.{method}.{raw_name}")
            return "Decimal", name, f"_decimalText({name})"
        if self.look(FLAGS, owner, method, raw_name):
            return "Set<InvoiceFlag>", name, f"_flagsToBits({name})"
        if self.look(DATE_TIMES, owner, method, raw_name):
            return "DateTime", name, f"_timestamp({name})"
        if base == "String":
            return kind, name, f"_optionalText({name})" if nullable else f"_text({name})"
        if kind == "core.List<int>":
            return "List<int>", name, f"_bytes({name})"
        if kind == "bool":
            return kind, name, name
        if kind == "int" and (owner, method, raw_name) in INTEGERS:
            return kind, name, f"_unsigned({name}, {self.look(INTEGERS, owner, method, raw_name) or 'null'}, '{name}')"
        if kind in self.enums:
            return kind, name, f"raw.{kind}.values[{name}.index]"
        if kind == "TaxExemption" and self.look(OPTIONAL_EXEMPTIONS, owner, method):
            return "TaxExemption?", name, f"({name} ?? TaxExemption())._raw"
        if kind in RESOURCES | VALUES:
            return kind, name, f"{name}._raw"
        fail(f"no conversion for the argument {owner}.{method}({kind} {raw_name})")

    def call(self, owner, method, params):
        """Return the Dart parameter list and the raw argument list."""
        converted, passed = [], []
        for kind, raw_name, named in parameters(params):
            kind, name, value = self.argument(owner, method, kind, raw_name)
            converted.append((kind, name))
            passed.append(f"{raw_name}: {value}" if named else value)
        required = [p for p in converted if not p[0].endswith("?")]
        optional = [p for p in converted if p[0].endswith("?")]
        kinds = [kind for kind, _ in required]
        # Names prevent silent mix-ups of many arguments or several of one type.
        all_named = len(required) > 3 or len(set(kinds)) < len(kinds) or self.look(NAMED, owner, method)
        groups = [] if all_named else [f"{k} {n}" for k, n in required]
        named = ([f"required {k} {n}" for k, n in required] if all_named else []) + [
            f"{k} {n}" for k, n in optional]
        if named:
            groups.append("{" + ", ".join(named) + "}")
        return ", ".join(groups), ", ".join(passed)

    def lists(self, owner, members):
        """Find `xLen()` counts and their `x(int index)` items."""
        names = {m[3]: m for m in members}
        found = {}
        for m in members:
            if m[4] or not m[3].endswith("Len") or (owner, m[3]) in OMITTED:
                continue
            stem = m[3][:-3]
            singular = stem.removesuffix("s")
            for item in (singular, singular + "At", stem, stem + "Message"):
                if item in names and names[item][4] == "int index":
                    found[m[3]] = (stem, names[item])
                    break
            else:
                fail(f"no items for {owner}.{m[3]}")
        return found

    def members(self, owner):
        source = self.classes[owner]
        found = [m for m in MEMBER.finditer(source) if m[3] != "dispose"]
        lists = self.lists(owner, found)
        items = {item[3] for _, item in lists.values()}
        for m in found:
            method = m[3]
            if self.look(OMITTED, owner, method) or method in items:
                continue
            if method.endswith("Present") and any(o[3] == method[:-7] for o in found):
                continue
            yield m, lists.get(method), any(o[3] == method + "Present" for o in found)

    def read(self, owner, m, items, optional, target):
        """Return (name, type, expression, documentation) of a zero-argument member."""
        source, method = self.classes[owner], m[3]
        if items:
            stem, item = items
            kind, value = self.returned(owner, item[3], item[2], f"{target}.{item[3]}(i)")
            name = self.look(RENAMED, owner, stem) or stem
            text = self.look(DOCS, owner, name)
            doc = comment(raw_doc(source, item.start()) if text is None else text)
            return name, f"List<{kind}>", f"_list({target}.{method}(), (i) => {value})", doc
        kind, value = self.returned(owner, method, m[2], f"{target}.{method}()")
        if optional:
            kind, value = kind + "?", f"{target}.{method}Present() ? {value} : null"
        return self.look(RENAMED, owner, method) or method, kind, value, self.doc(owner, method, source, m.start())

    def header(self, owner):
        source = self.classes[owner]
        return self.doc(owner, None, source, source.index(f"final class {owner} "))

    def handle(self, owner):
        members = []
        for m, items, optional in self.members(owner):
            method = m[3]
            if custom := self.look(CUSTOM, owner, method):
                members.append(custom)
                continue
            if not m[4] and not m[1] and not self.look(METHODS, owner, method):
                name, kind, value, doc = self.read(owner, m, items, optional, "_raw")
                plain_copy = kind.startswith("List<") or kind in SNAPSHOTS
                members.append(doc + (
                    f"late final {kind} {name} = _native(() => {value});" if plain_copy
                    else f"{kind} get {name} => _native(() => {value});"))
                continue
            doc = self.doc(owner, method, self.classes[owner], m.start())
            params, args = self.call(owner, method, m[4])
            name = self.look(RENAMED, owner, method) or method
            if m[1] and m[2] == owner:
                constructor = owner if method == "new_" else f"{owner}.{name}"
                members.append(f"{doc}factory {constructor}({params}) => {owner}._(_native(() => raw.{owner}.{method}({args})));")
                continue
            if m[1]:
                fail(f"static method {owner}.{method}")
            kind, value = self.returned(owner, method, m[2], f"_raw.{method}({args})")
            members.append(f"{doc}{kind} {name}({params}) => _native(() => {value});")
        members += EXTRA.get(owner, [])
        members.sort(key=lambda member: not re.search(r"^factory ", member, re.M))
        if owner in RESOURCES:
            members.append("/// Releases the native object. Calling this again does nothing; any other\n"
                           "/// use afterwards throws a [StateError].\nvoid dispose() => _raw.dispose();")
        return [f"{owner}._(this._raw);\n\nfinal raw.{owner} _raw;", *members]

    def snapshot(self, owner):
        fields, values = [], []
        for m, items, optional in self.members(owner):
            if m[1] or m[4]:
                fail(f"{owner}.{m[3]} is not a plain getter")
            if custom := self.look(SNAPSHOT_CUSTOM, owner, m[3]):
                fields.append(custom[0])
                values.append(custom[1])
                continue
            name, kind, value, doc = self.read(owner, m, items, optional, "native")
            fields.append(f"{doc}final {kind} {name};")
            values.append(f"{name} = {value}")
        return [
            f"{owner}._(raw.{owner} native)\n  : " + ",\n    ".join(values) + ";",
            f"static {owner} _from(raw.{owner} native) => _copy(native, native.dispose, {owner}._);",
            *fields,
        ]

    def enum(self, name):
        source = self.enums[name]
        body = source[source.index(f"enum {name} {{"):]
        # Documentation can contain a semicolon, so end at the last variant's own.
        end = re.search(r"^  \w+;$", body, re.M).end() - 1
        variants = body[body.index("{") + 1:end]
        lines = [comment(line.strip()[4:]).strip() if line.strip().startswith("///") else line.strip()
                 for line in variants.splitlines() if line.strip() and "// ignore" not in line]
        for line in lines:
            if not re.fullmatch(r"///.*|\w+,?", line):
                fail(f"enum {name} line {line!r}")
        for m in MEMBER.finditer(body):
            if not self.look(OMITTED, name, m[3]):
                fail(f"enum method {name}.{m[3]}")
        doc = self.doc(name, None, source, source.index(f"enum {name} "))
        return f"{doc}enum {name} {{\n  " + "\n  ".join(lines) + "\n}\n"

    def build(self):
        parts = []
        for owner in sorted(RESOURCES | VALUES | SNAPSHOTS):
            members = self.snapshot(owner) if owner in SNAPSHOTS else self.handle(owner)
            body = "\n\n".join(members).replace("\n", "\n  ").replace("\n  \n", "\n\n")
            parts.append(f"{self.header(owner)}final class {owner} {{\n  {body}\n}}\n")
        parts += [self.enum(name) for name in sorted(self.enums)]
        self.check_tables()
        return ("// Generated by scripts/generate_dart.py; do not edit.\n// dart format off\n\n"
                "part of 'facade.dart';\n\n" + "\n".join(parts))

    def check_tables(self):
        expected = set()
        for table in (OMITTED, RENAMED, RENAMED_ARGUMENTS, METHODS, INTEGERS, FLAGS, DATE_TIMES,
                      OPTIONAL_EXEMPTIONS, NAMED, CUSTOM, SNAPSHOT_CUSTOM, DOCS):
            expected |= set(table)
        for owner, methods in generate_kotlin.DECIMAL_OUTPUTS.items():
            expected |= {("decimal", owner, method) for method in methods}
        for (owner, method), names in generate_kotlin.DECIMAL_INPUTS.items():
            expected |= {("decimal", owner, method, name) for name in names}
        if unused := expected - self.used:
            fail(f"these table entries match nothing: {sorted(map(str, unused))}")


def build(sources):
    generate_kotlin.check_decimals()
    return Facade(sources).build()
