"""Deprecated bridge methods, shared by the binding generators.

Diplomat cannot mark a method as deprecated, so each generator adds its language's
marker. Keys are (class, method) in the bridge. Remove an entry together with its
bridge method.
"""

# COMPAT(1.0): callers of 0.8 use these methods in every binding; remove the entries of both tables
# and their methods in fatoora-ffi. The tables and the code that reads them can stay, empty.
# Methods kept under a former name; the values are the methods that replace them.

DEPRECATED = {
    ("FinalizedInvoice", "hash"): "compute_invoice_hash",
    ("SignedInvoice", "hash"): "compute_invoice_hash",
    ("Xml", "hash"): "compute_invoice_hash",
}

# Methods that no single method replaces; the values say what to do, in every language.
UNREPLACED = {
    ("InvoiceBuilder", "set_vat_category"):
        "Remove the call. It has no effect: every line has its own VAT category.",
    ("InvoiceData", "vat_category"):
        "Read the VAT breakdown of the totals. This is only the category of the first line.",
} | {
    (f"{kind}Request", "decode"):
        "Decode the whole HTTP response. A status and a body do not say if a part is missing, or how long to wait."
    for kind in ("Compliance", "Invoice", "Production", "Renewal")
}


def by_name(spell):
    """The table with every method spelled as in one language: `spell("a_b") == "aB"`."""
    return {(owner, spell(method)): spell(replacement)
            for (owner, method), replacement in DEPRECATED.items()}


def unreplaced(spell):
    """The table of methods without a replacement, with every method spelled by `spell`."""
    return {(owner, spell(method)): advice for (owner, method), advice in UNREPLACED.items()}


def require_all(found, table):
    """Stop the generator when an entry matches no generated method."""
    if missing := table.keys() - found:
        raise SystemExit(f"scripts/deprecations.py: these entries match nothing: {sorted(missing)}")
