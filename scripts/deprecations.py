"""Bridge methods kept under a former name, shared by the binding generators.

Diplomat cannot mark a method as deprecated, so each generator adds its language's
marker. Keys are (class, method) in the bridge; values are the method that replaces it.
Remove an entry together with its bridge method.
"""

DEPRECATED = {
    ("FinalizedInvoice", "hash"): "compute_invoice_hash",
    ("SignedInvoice", "hash"): "compute_invoice_hash",
    ("SignedInvoice", "invoice_hash"): "embedded_invoice_hash",
    ("Xml", "hash"): "compute_invoice_hash",
}


def by_name(spell):
    """The table with every method spelled as in one language: `spell("a_b") == "aB"`."""
    return {(owner, spell(method)): spell(replacement)
            for (owner, method), replacement in DEPRECATED.items()}


def require_all(found, table):
    """Stop the generator when an entry matches no generated method."""
    if missing := table.keys() - found:
        raise SystemExit(f"scripts/deprecations.py: these entries match nothing: {sorted(missing)}")
