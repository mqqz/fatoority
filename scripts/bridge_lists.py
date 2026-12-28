"""The lists of the bridge, shared by the C#, Kotlin and JavaScript generators.

Diplomat has no lists of objects, so the bridge gives a length and the item at an index.
The generators turn each pair into one read-only list and mark the pair as deprecated.
In C# and Kotlin the items are plain copies, `<Class>Data`, that nobody has to release.
In JavaScript the garbage collector releases the items, so they are the usual classes.

`check` stops a generator when a new length in the bridge has no entry here.
"""
from dataclasses import dataclass
from pathlib import Path
import re

import dart_docs

FFI = Path(__file__).resolve().parents[1] / "fatoora-ffi/src"


@dataclass(frozen=True)
class BridgeList:
    owner: str
    length: str
    item: str
    name: str
    # Only the items for which the method `kind[0]` returns the enum variant `kind[1]`.
    kind: tuple[str, str] | None = None


LISTS = (
    BridgeList("InvoiceData", "adjustments_len", "adjustment", "adjustments"),
    BridgeList("InvoiceData", "billing_references_len", "billing_reference", "billing_references"),
    BridgeList("InvoiceData", "line_items_len", "line_item", "line_items"),
    BridgeList("InvoiceData", "notes_len", "note_at", "notes"),
    BridgeList("InvoiceData", "payment_means_len", "payment_means", "payment_means"),
    BridgeList("InvoiceLineItem", "adjustments_len", "adjustment", "allowances", ("adjustment_kind", "Allowance")),
    BridgeList("InvoiceLineItem", "adjustments_len", "adjustment", "charges", ("adjustment_kind", "Charge")),
    BridgeList("InvoiceLineItem", "document_references_len", "document_reference", "document_references"),
    BridgeList("InvoiceLineItem", "tax_subtotals_len", "tax_subtotal", "tax_subtotals"),
    BridgeList("IssuanceReport", "additional_findings_len", "additional_finding", "additional_findings"),
    BridgeList("InvoiceTotals", "vat_breakdown_len", "vat_breakdown", "vat_breakdown"),
    BridgeList("LocallyValidatedInvoice", "warnings_len", "warning", "warnings"),
    BridgeList("Party", "identifiers_len", "identifier", "identifiers"),
    BridgeList("PaymentMeans", "instruction_notes_len", "instruction_note_at", "instruction_notes"),
    BridgeList("ValidationResults", "error_len", "error_message", "errors"),
    BridgeList("ValidationResults", "info_len", "info_message", "infos"),
    BridgeList("ValidationResults", "warning_len", "warning_message", "warnings"),
    BridgeList("ZatcaStageReport", "evaluated_assertions_len", "evaluated_assertion", "evaluated_assertions"),
    BridgeList("ZatcaStageReport", "findings_len", "finding", "findings"),
    BridgeList("ZatcaValidationReport", "stages_len", "stage", "stages"),
)
# The one class that is itself a list. Each generator writes its conversion, which copies
# all the binary values, by hand. Values: (length, item).
BYTES_LIST = ("BytesList", "len", "get")
# Lists that were there from the first release of their class. C# and Kotlin do not show their
# length and item, which nobody can have used. JavaScript never had them.
LIST_ONLY = {
    ("IssuanceReport", "additional_findings_len"), ("IssuanceReport", "additional_finding"),
    ("LocallyValidatedInvoice", "warnings_len"), ("LocallyValidatedInvoice", "warning"),
}
# Lengths that only the error conversion of each binding reads.
INTERNAL = {("BindingError", "issuance_findings_len")}

# Classes of the items, and of the objects inside them. C# and Kotlin copy them as `<Class>Data`.
DATA = (
    "Adjustment", "AllowanceCharge", "InvoiceLineItem", "InvoiceNote", "OriginalInvoiceRef", "OtherId",
    "PaymentMeans", "TaxExemption", "ValidationMessage", "VatBreakdown", "ZatcaFinding", "ZatcaRuleSource",
    "ZatcaStageReport",
)
DOCS = {
    ("InvoiceLineItem", "allowances"): "The discounts on this line.",
    ("InvoiceLineItem", "charges"): "The charges on this line.",
    ("IssuanceReport", "additional_findings"):
        "Findings of the checks that the profile does not have, about the counter and the certificate.",
    ("LocallyValidatedInvoice", "warnings"):
        "Every warning: those of the profile report, then those about the certificate.",
    ("PaymentMeans", "instruction_note"): "The first of the notes, or null when there is none.",
    ("ZatcaStageReport", "evaluated_assertions"): "Rules whose selected contexts were all evaluated.",
    ("ZatcaValidationReport", "stages"): "The report of each stage, in order.",
}


def camel(name):
    head, *rest = name.split("_")
    return head + "".join(part.title() for part in rest)


def pascal(name):
    return "".join(part[:1].upper() + part[1:] for part in name.split("_"))


def bridge_docs():
    """The documentation of every bridge method and class: {(class, method or None): text}."""
    found = {}
    for path in sorted(FFI.glob("*.rs")):
        owner, doc = None, []
        for line in path.read_text().splitlines():
            if comment := re.match(r"\s*/// ?(.*)", line):
                doc.append(comment[1])
                continue
            if impl := re.match(r"\s*impl (?:ffi::)?(\w+) \{", line):
                owner = impl[1]
            elif struct := re.match(r"\s*pub struct (\w+)", line):
                found[struct[1], None] = "\n".join(doc)
            elif method := re.match(r"\s*pub fn (\w+)", line):
                found[owner, method[1]] = "\n".join(doc)
            if not line.strip().startswith("#["):
                doc = []
    return found


def documentation():
    """A function that returns the text for a member of a list owner or of a plain copy.

    The bridge documents what needs an explanation, `dart_docs.py` the rest.
    """
    bridge, plain = bridge_docs(), dart_docs.entries()

    def text(owner, member):
        found = (DOCS.get((owner, member)) or bridge.get((owner, member))
                 or plain.get((owner, camel(member) if member else None)))
        if not found:
            raise SystemExit(f"scripts/bridge_lists.py: no documentation for {owner}.{member}")
        return found
    return text


# COMPAT(1.0): callers of 0.8 use the length and the item at an index in C#, Kotlin, Java and
# JavaScript; leave them out there, also those of BYTES_LIST. The C# generator can treat them as
# LIST_ONLY. The Kotlin generator then still needs the types of the items for its plain copies, and
# the JavaScript generator does not read LIST_ONLY yet.
def deprecated():
    """{(class, method): name of the list that replaces it}; a pair can have two lists."""
    result = {}
    for entry in LISTS:
        for method in (entry.length, entry.item, *(entry.kind or ())[:1]):
            result.setdefault((entry.owner, method), []).append(entry.name)
    return result


def check():
    """Stop when a length in the bridge is not in the tables above, or the other way round."""
    methods = set(bridge_docs())
    lengths = {(owner, method) for owner, method in methods
               if method and (method == "len" or method.endswith("_len"))}
    listed = {(entry.owner, entry.length) for entry in LISTS} | {BYTES_LIST[:2]} | INTERNAL
    if lengths != listed:
        raise SystemExit(f"scripts/bridge_lists.py: update LISTS for {sorted(lengths ^ listed)}")
    if missing := (set(deprecated()) | LIST_ONLY) - methods:
        raise SystemExit(f"scripts/bridge_lists.py: not in the bridge: {sorted(missing)}")
