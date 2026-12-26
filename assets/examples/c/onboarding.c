#include "fatoora.h"

// --8<-- [start:onboard]
FatooraStatus onboard(const FatooraZatcaClient *client, const FatooraCsr *csr, const char *otp,
                      FatooraSignedInvoice *const *samples, size_t count,
                      FatooraProductionCsid **out, FatooraError **error) {
    FatooraComplianceCsid *compliance = NULL;
    FatooraStatus status = fatoora_zatca_client_request_compliance_csid(client, csr, otp, &compliance, error);
    for (size_t i = 0; i < count && status == FATOORA_OK; i++) {
        FatooraValidationResponse *response = NULL;
        status = fatoora_zatca_client_check_invoice_compliance(client, samples[i], compliance, &response, error);
        if (status == FATOORA_OK) status = fatoora_validation_response_ensure_accepted(response, error);
        fatoora_validation_response_free(response);
    }
    if (status == FATOORA_OK) status = fatoora_zatca_client_request_production_csid(client, compliance, out, error);
    fatoora_compliance_csid_free(compliance);
    return status;
}
// --8<-- [end:onboard]

// --8<-- [start:clear]
/* Sets *xml to the cleared XML, which is the invoice to give the buyer, or to NULL
   if ZATCA returned none: then use the one stored the first time, not the XML you sent.
   Free it with fatoora_string_free. */
FatooraStatus clear_invoice(const FatooraZatcaClient *client, const FatooraSignedInvoice *invoice,
                            const FatooraProductionCsid *credentials, char **xml, FatooraError **error) {
    FatooraValidationResponse *response = NULL;
    FatooraStatus status = fatoora_zatca_client_clear_standard_invoice(
        client, invoice, credentials, FATOORA_CLEARANCE_ENABLED, "en", &response, error);
    if (status == FATOORA_OK) status = fatoora_validation_response_ensure_accepted(response, error);
    if (status == FATOORA_OK) status = fatoora_validation_response_cleared_invoice_xml(response, xml, error);
    fatoora_validation_response_free(response);
    return status;
}
// --8<-- [end:clear]
