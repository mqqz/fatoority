"""Build the public Dart classes (lib/src/facade.g.dart) from the raw bindings.

Used by generate_dart.py. Handles, byte buffers and decimal strings of the raw
API become plain Dart types. Anything the tables below do not cover stops the
generator, so a bridge change cannot silently reach or miss the public API.
"""
import re

import dart_docs
import deprecations
import generate_kotlin

# Objects the caller releases with dispose().
RESOURCES = {
    "Certificate", "ClearedInvoice", "FinalizedInvoice", "InvoiceBuilder", "InvoiceSigner",
    "LineItemBuilder", "LocallyValidatedInvoice", "PendingCsrSignature", "PendingInvoiceSignature",
    "PendingXmlSignature", "SignedInvoice", "SigningKey",
}
# Small immutable inputs that keep a native object, which needs no explicit release.
HANDLES = {"ChainPosition", "ComplianceCsid", "Csr", "CsrProperties", "ProductionCsid", "PublicKey"}
# Plain Dart values that are also inputs. They keep their exact native state as JSON
# and lend a temporary native object to each call.
VALUES = {
    "Address", "Adjustment", "AllowanceCharge", "InvoiceLineItem", "OriginalInvoiceRef",
    "PaymentMeans", "TaxExemption", "VatBreakdown",
}
# Results copied into plain Dart objects.
SNAPSHOTS = {
    "InvoiceData", "InvoiceNote", "InvoiceTotals", "IssuanceReport", "OtherId", "Party", "ValidationMessage",
    "ValidationResults", "ZatcaFinding", "ZatcaRuleSource", "ZatcaStageReport",
    "ZatcaValidationReport",
}
# Written by hand in lib/src, or converted to a Dart type.
HANDWRITTEN = {
    "BindingError", "Bytes", "BytesList", "ComplianceRequest", "Config", "HttpResponse", "InvoiceRequest",
    "ProductionRequest", "RenewalOutcome", "RenewalRequest", "ValidationResponse",
    "VatId", "Xml", "ZatcaClient", "ZatcaClientBuilder",
}
HANDWRITTEN_SNAPSHOTS = {"ValidationResponse"}

# Raw members left out, with the reason.
OMITTED = {
    ("Address", "withProvince"): "an Address() argument",
    ("InvoiceBuilder", "newWithReference"): "an InvoiceBuilder() argument",
    ("InvoiceData", "note"): "notes.first",
    ("InvoiceData", "originalInvoiceRef"): "billingReferences.first",
    ("InvoiceFlag", "bit"): "flags are a Set<InvoiceFlag>",
    ("InvoiceLineItem", "adjustmentKind"): "allowances and charges",
    ("Party", "otherId"): "identifiers.first",
    ("PaymentMeans", "instructionNote"): "instructionNotes.first",
    ("SignedInvoice", "intoXml"): "xml, without consuming the invoice",
}
OMITTED |= {(owner, method): "the private state" for owner in VALUES for method in ("fromJson", "toJson")}
# Public names, where the raw one does not read well in Dart.
RENAMED = {
    ("ComplianceCsid", "env"): "environment",
    ("Csr", "subjectString"): "subject",
    ("CsrProperties", "fromStr"): "parse",
    ("InvoiceBuilder", "setIssueDatetime"): "setIssueDateTime",
    ("InvoiceData", "issueDatetime"): "issueDateTime",
    ("ProductionCsid", "env"): "environment",
    ("SignedInvoice", "certHash"): "certificateHash",
    ("SignedInvoice", "serial"): "serialNumber",
    ("SignedInvoice", "signedPropsHash"): "signedPropertiesHash",
    ("ValidationResults", "error"): "errors",
    ("ValidationResults", "info"): "infos",
    ("ValidationResults", "warning"): "warnings",
}
# COMPAT(1.0): callers of 0.8 use `signedHash` in Dart; remove this table and the code for it.
# Former public names that only Dart had, kept as deprecated aliases.
FORMER = {("SignedInvoice", "invoiceHash"): "signedHash"}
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
    ("Certificate", "publicKey"), ("Certificate", "toDer"), ("Certificate", "toPem"),
    ("Certificate", "publicKeySpkiDer"), ("ClearedInvoice", "signerCertificate"),
    ("ClearedInvoice", "verifySignature"), ("ComplianceCsid", "certificate"),
    ("ProductionCsid", "certificate"), ("Csr", "toBase64"), ("Csr", "toDer"),
    ("Csr", "toPem"), ("Csr", "toPemBase64"), ("Csr", "publicKey"), ("Csr", "verify"),
    ("SigningKey", "publicKey"),
    ("InvoiceBuilder", "build"), ("InvoiceSigner", "certificate"), ("LineItemBuilder", "build"),
    ("AllowanceCharge", "omitVatRate"), ("VatBreakdown", "omitVatRate"),
    ("FinalizedInvoice", "computeInvoiceHash"), ("SignedInvoice", "computeInvoiceHash"),
    ("LocallyValidatedInvoice", "invoice"),
    ("PublicKey", "toSec1"), ("PublicKey", "toSpkiDer"), ("PublicKey", "toSpkiPem"),
    ("SignedInvoice", "toSubmissionJson"), ("SignedInvoice", "toXmlBase64"),
    ("SigningKey", "toDer"), ("SigningKey", "toPem"),
}
# Every integer argument, with its largest accepted value (None: 2^63 - 1).
INTEGERS = {
    ("AllowanceCharge", "withTaxCategoryCount", "count"): None,
    ("ChainPosition", "after", "previousCounter"): None,
    ("InvoiceBuilder", "setInvoiceCounter", "value"): None,
}
FLAGS = {("InvoiceBuilder", "setFlags", "value"), ("InvoiceData", "flags")}
DATE_TIMES = {
    ("Certificate", "notAfter"), ("Certificate", "notBefore"),
    ("InvoiceData", "issueDatetime"),
    ("SignedInvoice", "validateForIssuance", "evaluatedAt"),
    ("InvoiceSigner", "signAt", "signingTime"), ("InvoiceSigner", "signXmlAt", "signingTime"),
    ("FinalizedInvoice", "beginSigningAt", "signingTime"),
    ("ZatcaValidationReport", "evaluatedAt"),
}
# Methods that use up a native object, even when they fail. The value is the
# argument used up instead of the receiver.
CONSUMING = {
    ("InvoiceBuilder", "build"): None, ("LineItemBuilder", "build"): None,
    ("InvoiceSigner", "sign"): "invoice",
    ("InvoiceSigner", "signAt"): "invoice",
} | {(f"Pending{kind}Signature", method): None
     for kind in ("Csr", "Invoice", "Xml") for method in ("finishDer", "finishRaw")}
# What a used-up object has been, for the error message.
CONSUMED = {
    "FinalizedInvoice": "signed", "InvoiceBuilder": "built", "LineItemBuilder": "built",
    "PendingCsrSignature": "finished", "PendingInvoiceSignature": "finished",
    "PendingXmlSignature": "finished",
}
READABLE_AFTERWARDS = {(f"Pending{kind}Signature", "prehash") for kind in ("Csr", "Invoice", "Xml")}
# Exemptions only apply to some VAT categories, so these take one optionally.
OPTIONAL_EXEMPTIONS = {
    ("AllowanceCharge", "new_"), ("InvoiceBuilder", "addAllowance"),
    ("InvoiceBuilder", "addCharge"), ("VatBreakdown", "new_"),
}
# Named like its sibling methods, though its own arguments could be positional.
NAMED = {("InvoiceBuilder", "setBuyer")}

# Replacement members: (class, raw method) -> Dart source.
CUSTOM = {
    ("ChainPosition", "invoiceCounter"): """\
/// The invoice counter value (ICV) of the invoice at this position.
///
/// Throws a [StateError] if it is above 2^63 - 1, the largest Dart integer.
int get invoiceCounter {
  final counter = _native(() => _raw.invoiceCounter());
  return counter >= 0 ? counter : throw StateError('The invoice counter does not fit a Dart int');
}""",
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
}) => _native(() {
  final address = raw.Address.new_(_text(countryCode), _text(city), _text(street), _text(buildingNumber), _text(postalCode), additionalStreet: _optionalText(additionalStreet), additionalNumber: _optionalText(additionalNumber), district: _optionalText(district));
  if (province == null) return Address._from(address);
  return Address._from(_copy(address, address.dispose, (native) => native.withProvince(_text(province))));
});""",
} | {(owner, "decodeResponse"): f"""\
/// Decodes the [response] to a {request}, for example one
/// stored before a restart.{note}
///
/// The result is the same as from [PreparedRequest.decodeResponse]. [environment] is
/// the one the request went to: the response does not say it. The body has the token
/// and secret, so protect it like the credentials.
///
/// Throws the [FatooraException] that describes an unsuccessful response, or a
/// [NetworkException] if the body is not complete and had the credentials.
factory {owner}.decodeResponse(
  Environment environment,
  ZatcaHttpResponse response,
) => {owner}._(response._decode((native) => raw.{owner}.decodeResponse(raw.Environment.values[environment.index], native)));"""
     for owner, request, note in (
         ("ComplianceCsid", "request for compliance credentials", ""),
         ("ProductionCsid", "first request for production credentials",
          " Decode a renewal with\n/// [RenewalOutcome.decodeResponse] instead."))}
# Snapshot fields that need their own source: (declarations, initializers, compared fields).
SNAPSHOT_CUSTOM = {
    ("InvoiceLineItem", "adjustmentsLen"): ("""\
/// Discounts on this line.
final List<Adjustment> allowances;

/// Charges on this line.
final List<Adjustment> charges;""",
        "allowances = _lineAdjustments(native, raw.AdjustmentKind.allowance),\n"
        "    charges = _lineAdjustments(native, raw.AdjustmentKind.charge)", ("allowances", "charges")),
    ("InvoiceData", "invoiceCounter"): ("""\
final int _invoiceCounter;

/// The invoice counter value (ICV).
///
/// Throws a [StateError] if the invoice has one above 2^63 - 1, the largest
/// Dart integer.
int get invoiceCounter => _invoiceCounter >= 0
    ? _invoiceCounter
    : throw StateError('The invoice counter does not fit a Dart int');""",
        "_invoiceCounter = native.invoiceCounter()", ("_invoiceCounter",)),
    ("ZatcaValidationReport", "toJson"): ("""\
final String _json;

/// The report in the library's stable JSON form.
Map<String, Object?> toJson() => jsonDecode(_json) as Map<String, Object?>;""",
        "_json = native.toJson()", ()),
    ("IssuanceReport", "toJson"): ("""\
final String _json;

/// The report in the library's stable JSON form, to store.
Map<String, Object?> toJson() => jsonDecode(_json) as Map<String, Object?>;""",
        "_json = native.toJson()", ()),
}
# Replacements for documentation written for the raw API.
DOCS = {
    ("InvoiceBuilder", None): """\
Builds an invoice step by step.

Setters return nothing; chain them with cascades (`..`). [build] consumes the
builder, even when it fails. Any later call throws a [StateError].""",
    ("InvoiceBuilder", "setIssueDateTime"): "Sets the issue time, written in Riyadh time without fractions of a second.",
    ("InvoiceBuilder", "setFlags"): "Sets the invoice flags, replacing any set earlier.",
    ("InvoiceBuilder", "setInvoiceCounter"): "Sets the invoice counter value (ICV).",
    ("InvoiceBuilder", "addAllowance"): "Adds a document-level allowance (discount).",
    ("InvoiceBuilder", "addCharge"): "Adds a document-level charge.",
    ("InvoiceFlag", None): "Characteristics of an invoice.",
    ("LineItemBuilder", None): """\
Builds a line item from explicit values, for amounts [InvoiceLineItem.new] would calculate.

[build] consumes the builder, even when it fails.""",
    ("Certificate", "notBefore"): "Start of the validity period.",
    ("InvoiceSigner", "signAt"): """\
[sign] at a time that you give instead of the time of the system clock, for an
application that decides with another clock, such as its database, and for tests.

The certificate must be valid at [signingTime], and it is the signing time in the
invoice, which states it in UTC and whole seconds.""",
    ("InvoiceSigner", "signXmlAt"): """\
[signXml] at a time that you give instead of the time of the system clock, for an
application that decides with another clock, such as its database, and for tests.

The certificate must be valid at [signingTime], and it is the signing time in the
invoice, which states it in UTC and whole seconds.""",
    ("FinalizedInvoice", "beginSigningAt"): """\
[beginSigning] at a time that you give instead of the time of the system clock, for an
application that decides with another clock, such as its database, and for tests.

The certificate must be valid at [signingTime], and it is the signing time in the
invoice, which states it in UTC and whole seconds.""",
    ("Certificate", "notAfter"): "End of the validity period, inclusive.",
    ("CsrProperties", "parse"): "Parses `csr.*` properties text.",
    ("CsrProperties", "fromFile"): "Loads a `csr.*` properties file.",
    ("PendingInvoiceSignature", None): "An invoice prepared for an external signer. Sign [prehash] as it is, then finish.",
    ("PendingXmlSignature", None): "Invoice XML prepared for an external signer. Sign [prehash] as it is, then finish.",
    ("PendingCsrSignature", None): "A CSR prepared for an external signer. Sign [prehash] as it is, then finish.",
    ("LocallyValidatedInvoice", "warnings"): "Every warning: those of the profile report, then those about the certificate.",
    ("IssuanceReport", "additionalFindings"):
        "Findings of the checks that the profile does not have, about the counter and the certificate.",
    ("SignedInvoice", "validateForIssuance"): """\
Checks the invoice strictly, as the last step before you issue and send it.

Runs every stage of the local ZATCA profile that applies, and checks that the
invoice has the counter and previous hash of [position], and that the signing
certificate has the VAT number of the seller (the buyer, if self-billed),
permits this type of invoice and is within its validity period. A certificate
that states no VAT number or no invoice types gives a warning.

[evaluatedAt] is the time for the time-dependent rules and the certificate, now
by default.

Throws an [IssuanceValidationException] with every finding if a check finds an
error. Success does not mean that ZATCA accepts the invoice.

Like [Xml.validateZatca], this runs all the rules before it returns, and the
first call also loads them. In a user interface, run it on another isolate.
Native objects cannot go there, so write a function that only takes the signed
XML, and the counter and hash of the invoice before this one:

```dart
Future<void> checkBeforeIssuing(String xml, int previousCounter, String previousHash) =>
    Isolate.run(() {
      final invoice = SignedInvoice.fromXml(xml);
      final position = ChainPosition.after(previousCounter, previousHash);
      invoice.validateForIssuance(position).dispose();
      invoice.dispose();
    });
```

It throws the same exception if a check fails.""",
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
if repeated := DOCS.keys() & dart_docs.entries().keys():
    raise SystemExit(f"scripts/dart_docs.py: also in dart_facade.py: {sorted(map(str, repeated))}")
DOCS |= dart_docs.entries()

# A deprecated method of a handwritten class is handwritten too.
DEPRECATED, UNREPLACED = ({key: value for key, value in table.items() if key[0] not in HANDWRITTEN}
                          for table in (deprecations.by_name(generate_kotlin.camel),
                                        deprecations.unreplaced(generate_kotlin.camel)))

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


def deprecated(replacement):
    return f"/// The former name of [{replacement}].\n@Deprecated('Renamed to {replacement}')\n"


class Facade:
    def __init__(self, sources):
        self.classes, self.enums = {}, {}
        for path, source in sorted(sources.items()):
            if m := re.search(r"^final class (\w+) implements ffi\.Finalizable", source, re.M):
                self.classes[m[1]] = source
            elif m := re.search(r"^enum (\w+) \{", source, re.M):
                self.enums[m[1]] = source
        known = RESOURCES | HANDLES | VALUES | SNAPSHOTS | HANDWRITTEN
        if known != self.classes.keys():
            fail(f"classify these classes: {sorted(known ^ self.classes.keys())}")
        self.used, self.undocumented, self.consumed = set(), [], set()

    def look(self, table, *key):
        """Read a table entry and remember it, so unused entries are reported."""
        if key in table:
            self.used.add(key)
            return table[key] if isinstance(table, dict) else True
        return None

    def doc(self, owner, method, source, position):
        name = self.look(RENAMED, owner, method) or method
        text = self.look(DOCS, owner, name)
        if replacement := self.look(DEPRECATED, owner, method):
            replacement = RENAMED.get((owner, replacement), replacement)
            return deprecated(replacement)
        if advice := self.look(UNREPLACED, owner, method):
            return f"/// Deprecated: {advice}\n@Deprecated('{advice}')\n"
        text = raw_doc(source, position) if text is None else text
        if not text:
            self.undocumented.append(owner if name is None else f"{owner}.{name}")
        return comment(text)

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
        if base in SNAPSHOTS | VALUES | HANDWRITTEN_SNAPSHOTS:
            return convert(base, lambda e: f"{base}._from({e})")
        if base in RESOURCES | HANDLES:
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
        if (owner, method) == ("InvoiceBuilder", "setIssueDatetime"):
            return "DateTime", name, f"_riyadhTime({name})"
        if self.look(DATE_TIMES, owner, method, raw_name):
            return ("DateTime?", name, f"_optionalTimestamp({name})") if nullable else (
                "DateTime", name, f"_timestamp({name})")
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
            return "TaxExemption?", name, f"({name} ?? TaxExemption())._lend(scope)"
        if kind in VALUES:
            return kind, name, f"{name}._lend(scope)"
        if kind in RESOURCES | HANDLES:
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
            return name, f"List<{kind}>", f"_list({target}.{method}(), (i) => {value})", self.doc(
                owner, name, source, item.start())
        kind, value = self.returned(owner, method, m[2], f"{target}.{method}()")
        if optional:
            kind, value = kind + "?", f"{target}.{method}Present() ? {value} : null"
        return self.look(RENAMED, owner, method) or method, kind, value, self.doc(owner, method, source, m.start())

    def header(self, owner):
        source = self.classes[owner]
        return self.doc(owner, None, source, source.index(f"final class {owner} "))

    def native_call(self, expression):
        """Run a native call, releasing the native objects its arguments lend it."""
        return f"_lending((scope) => {expression})" if "(scope)" in expression else f"_native(() => {expression})"

    def handle(self, owner):
        members = []
        consumed = CONSUMED.get(owner)
        for m, items, optional in self.members(owner):
            method = m[3]
            if custom := self.look(CUSTOM, owner, method):
                members.append(custom)
                continue
            if not m[4] and not m[1] and not self.look(METHODS, owner, method):
                target = "_handle" if self.look(READABLE_AFTERWARDS, owner, method) else "_raw"
                name, kind, value, doc = self.read(owner, m, items, optional, target)
                plain_copy = kind.startswith("List<") or kind in SNAPSHOTS
                members.append(doc + (
                    f"late final {kind} {name} = _native(() => {value});" if plain_copy
                    else f"{kind} get {name} => _native(() => {value});"))
                if former := self.look(FORMER, owner, method):
                    members.append(f"{deprecated(name)}{kind} get {former} => {name};")
                continue
            doc = self.doc(owner, method, self.classes[owner], m.start())
            params, args = self.call(owner, method, m[4])
            name = self.look(RENAMED, owner, method) or method
            if m[1] and m[2] == owner:
                constructor = owner if method == "new_" else f"{owner}.{name}"
                members.append(f"{doc}factory {constructor}({params}) => {owner}._({self.native_call(f'raw.{owner}.{method}({args})')});")
                continue
            if m[1]:
                fail(f"static method {owner}.{method}")
            target = "_raw"
            if (owner, method) in CONSUMING:
                used_up = self.look(CONSUMING, owner, method)
                if used_up:
                    args = args.replace(f"{used_up}._raw", "native")
                else:
                    target = "native"
            kind, value = self.returned(owner, method, m[2], f"{target}.{method}({args})")
            if (owner, method) in CONSUMING:
                value = f"{used_up + '.' if used_up else ''}_consume((native) => {value})"
            members.append(f"{doc}{kind} {name}({params}) => {self.native_call(value)};")
        members.sort(key=lambda member: not re.search(r"^factory ", member, re.M))
        if owner in RESOURCES:
            members.append("/// Releases the native object. Calling this again does nothing; any other\n"
                           "/// use afterwards throws a [StateError].\n"
                           f"void dispose() => {'_handle' if consumed else '_raw'}.dispose();")
        if not consumed:
            return [f"{owner}._(this._raw);\n\nfinal raw.{owner} _raw;", *members]
        self.consumed.add(owner)
        return [f"""\
{owner}._(this._handle);

final raw.{owner} _handle;
bool _consumed = false;

raw.{owner} get _raw => _consumed
    ? throw StateError('This {owner} was already {consumed}')
    : _handle;

T _consume<T>(T Function(raw.{owner} native) action) {{
  final native = _raw;
  try {{
    final result = action(native);
    _consumed = true;
    return result;
  }} on raw.BindingError {{
    // A failed native call uses the object up too.
    _consumed = true;
    rethrow;
  }}
}}""", *members]

    def snapshot(self, owner):
        fields, values, compared, members = [], [], [], []
        for m, items, optional in self.members(owner):
            method = m[3]
            if custom := self.look(CUSTOM, owner, method):
                members.append(custom)
                continue
            if custom := self.look(SNAPSHOT_CUSTOM, owner, method):
                fields.append(custom[0])
                values.append(custom[1])
                compared += custom[2]
                continue
            if owner in VALUES and (m[1] or m[4] or self.look(METHODS, owner, method)):
                doc = self.doc(owner, method, self.classes[owner], m.start())
                params, args = self.call(owner, method, m[4])
                if m[2] != owner:
                    fail(f"{owner}.{method} does not return a new {owner}")
                target = f"raw.{owner}" if m[1] else "_lend(scope)"
                call = self.native_call(f"{owner}._from({target}.{method}({args}))")
                name = owner if method == "new_" else f"{owner}.{method}"
                members.append(f"{doc}factory {name}({params}) => {call};" if m[1]
                               else f"{doc}{owner} {method}({params}) => {call};")
                continue
            if m[1] or m[4]:
                fail(f"{owner}.{method} is not a plain getter")
            name, kind, value, doc = self.read(owner, m, items, optional, "native")
            if "@Deprecated" in doc:  # A use of the member here would be reported too.
                members.append(f"{doc}{kind} get {name} => _{name};")
                name = f"_{name}"
                doc = ""
            fields.append(f"{doc}final {kind} {name};")
            values.append(f"{name} = {value}")
            compared.append(name)
        members.sort(key=lambda member: not re.search(r"^factory ", member, re.M))
        state = []
        if owner in VALUES:
            values.append("_state = native.toJson()")
            state = ["/// The exact native value. It stays private: its format is not stable.\nfinal String _state;",
                     f"raw.{owner} _lend(_Scope scope) {{\n  final native = raw.{owner}.fromJson(_state);\n"
                     "  scope.add(native.dispose);\n  return native;\n}"]
        return [
            f"{owner}._(raw.{owner} native)\n  : " + ",\n    ".join(values) + ";",
            f"static {owner} _from(raw.{owner} native) => _copy(native, native.dispose, {owner}._);",
            *members, *fields, *state,
            f"@override\nString get _name => '{owner}';",
            "@override\nMap<String, Object?> get _fields => {" + ", ".join(
                f"'{name.lstrip('_')}': {name}" for name in compared) + "};",
        ]

    def enum(self, name):
        source = self.enums[name]
        body = source[source.index(f"enum {name} {{"):]
        # Documentation can contain a semicolon, so end at the last variant's own.
        end = re.search(r"^  \w+;$", body, re.M).end() - 1
        variants = body[body.index("{") + 1:end]
        previous = ""
        for line in variants.splitlines():
            line = line.strip()
            if re.fullmatch(r"\w+,?", line) and not previous.startswith("///") and (
                    name, line.rstrip(",")) not in DOCS:
                self.undocumented.append(f"{name}.{line.rstrip(',')}")
            previous = line if line and "// ignore" not in line else previous
        lines = [comment(line.strip()[4:]).strip() if line.strip().startswith("///") else line.strip()
                 for line in variants.splitlines() if line.strip() and "// ignore" not in line]
        lines = [part for line in lines for part in (
            [*comment(self.look(DOCS, name, line.rstrip(",")) or "").splitlines(), line]
            if not line.startswith("///") else [line])]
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
        for owner in sorted(RESOURCES | HANDLES | VALUES | SNAPSHOTS):
            plain = owner in SNAPSHOTS | VALUES
            members = self.snapshot(owner) if plain else self.handle(owner)
            body = "\n\n".join(members).replace("\n", "\n  ").replace("\n  \n", "\n\n")
            parts.append(f"{self.header(owner)}final class {owner} {'with _Value ' if plain else ''}{{\n  {body}\n}}\n")
        parts += [self.enum(name) for name in sorted(self.enums)]
        if self.undocumented:
            fail("add these to DOCS: " + ", ".join(sorted(self.undocumented)))
        self.check_tables()
        return ("// Generated by scripts/generate_dart.py; do not edit.\n// dart format off\n\n"
                "part of 'facade.dart';\n\n" + "\n".join(parts))

    def check_tables(self):
        expected = set()
        for table in (OMITTED, RENAMED, FORMER, RENAMED_ARGUMENTS, METHODS, INTEGERS, FLAGS, DATE_TIMES,
                      OPTIONAL_EXEMPTIONS, NAMED, CUSTOM, SNAPSHOT_CUSTOM, CONSUMING,
                      READABLE_AFTERWARDS, DEPRECATED, UNREPLACED, DOCS):
            expected |= set(table)
        for owner, methods in generate_kotlin.DECIMAL_OUTPUTS.items():
            expected |= {("decimal", owner, method) for method in methods}
        for (owner, method), names in generate_kotlin.DECIMAL_INPUTS.items():
            expected |= {("decimal", owner, method, name) for name in names}
        if self.consumed != CONSUMED.keys():
            fail(f"these classes are not used up: {sorted(CONSUMED.keys() - self.consumed)}")
        if unused := expected - self.used:
            fail(f"these table entries match nothing: {sorted(map(str, unused))}")


def build(sources):
    generate_kotlin.check_decimals()
    return Facade(sources).build()
