from fatoora import (ClearanceDisabledError, ClearanceMode, Csr, FinalizedInvoice, InvoiceSigner, ProductionCsid,
                     SignedInvoice, SigningKey, ValidationResponse, ZatcaClient)


# --8<-- [start:onboard]
def onboard(client: ZatcaClient, csr: Csr, key: SigningKey, otp: str,
            samples: list[FinalizedInvoice]) -> ProductionCsid:
    compliance = client.request_compliance_csid(csr, otp)
    signer = InvoiceSigner(compliance.certificate, key)
    for sample in samples:
        client.check_invoice_compliance(sample.sign(signer), compliance).ensure_accepted()
    return client.request_production_csid(compliance)
# --8<-- [end:onboard]


# --8<-- [start:signer]
def signer(credentials: ProductionCsid, key: SigningKey) -> InvoiceSigner:
    """Sign real invoices with the certificate in the final credentials."""
    certificate = credentials.certificate
    print("Renew before", certificate.not_after)
    return InvoiceSigner(certificate, key)
# --8<-- [end:signer]


# --8<-- [start:clear]
def clear(client: ZatcaClient, invoice: SignedInvoice, credentials: ProductionCsid) -> str | None:
    """Return the cleared XML, which is the invoice to give the buyer.

    ``None`` means that ZATCA accepted the invoice, but did not return it. Look for the
    cleared invoice in an earlier response. Do not give the buyer the XML you sent.
    Any other problem raises an error.
    """
    response = client.clear_standard_invoice(invoice, credentials, clearance=ClearanceMode.ENABLED)
    response.ensure_accepted()
    if response.cleared_invoice_base64 is None:
        return None
    return response.match_cleared_invoice(invoice).xml
# --8<-- [end:clear]


# --8<-- [start:clear-or-report]
def clear_or_report(client: ZatcaClient, invoice: SignedInvoice, credentials: ProductionCsid) -> ValidationResponse:
    """Clear a standard invoice, or report the same one if ZATCA says that clearance is disabled."""
    try:
        response = client.clear_standard_invoice(invoice, credentials, clearance=ClearanceMode.ENABLED)
    except ClearanceDisabledError:
        response = client.report_standard_invoice(invoice, credentials)
    response.ensure_accepted()
    return response
# --8<-- [end:clear-or-report]
