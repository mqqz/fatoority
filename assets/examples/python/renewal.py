from collections.abc import Callable, Iterable

from fatoora import (ComplianceCsid, ComplianceRequired, Csr, ProductionCsid, Renewed, SignedInvoice,
                     ZatcaClient)


# --8<-- [start:renew]
def renew(client: ZatcaClient, current: ProductionCsid, csr: Csr, otp: str,
          sign_samples: Callable[[ComplianceCsid], Iterable[SignedInvoice]]) -> ProductionCsid:
    """Return the new credentials. Keep using ``current`` until then."""
    match client.renew_csid(current, csr, otp):
        case Renewed(credentials):
            return credentials
        case ComplianceRequired(compliance):
            for invoice in sign_samples(compliance):
                client.check_invoice_compliance(invoice, compliance).ensure_accepted()
            return client.request_production_csid(compliance)
# --8<-- [end:renew]
