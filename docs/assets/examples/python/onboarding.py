from fatoora import ClearanceMode, ComplianceCsid, Csr, ProductionCsid, SignedInvoice, ZatcaClient


# --8<-- [start:onboard]
def onboard(client: ZatcaClient, csr: Csr, otp: str, samples: list[SignedInvoice]) -> ProductionCsid:
    compliance: ComplianceCsid = client.request_compliance_csid(csr, otp)
    for invoice in samples:
        client.check_invoice_compliance(invoice, compliance).ensure_accepted()
    return client.request_production_csid(compliance)
# --8<-- [end:onboard]


# --8<-- [start:clear]
def clear(client: ZatcaClient, invoice: SignedInvoice, credentials: ProductionCsid) -> str:
    """Return the cleared XML, which is the invoice to give the buyer."""
    response = client.clear_standard_invoice(invoice, credentials, clearance=ClearanceMode.ENABLED)
    response.ensure_accepted()
    cleared = response.cleared_invoice_xml
    if cleared is None:
        raise RuntimeError("ZATCA returned no cleared invoice: use the one stored the first time")
    return cleared
# --8<-- [end:clear]
