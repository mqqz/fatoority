#include <stdio.h>
#include "fatoora.h"

// --8<-- [start:onboard]
/* Signing uses up the samples, but you still free them. */
FatooraStatus onboard(const FatooraZatcaClient *client, const FatooraCsr *csr, const FatooraSigningKey *key,
                      const char *otp, FatooraFinalizedInvoice *const *samples, size_t count,
                      FatooraProductionCsid **out, FatooraError **error) {
    FatooraComplianceCsid *compliance = NULL;
    FatooraCertificate *certificate = NULL;
    FatooraInvoiceSigner *signer = NULL;
    FatooraStatus status = fatoora_zatca_client_request_compliance_csid(client, csr, otp, &compliance, error);
    if (status == FATOORA_OK) status = fatoora_compliance_csid_certificate(compliance, &certificate, error);
    if (status == FATOORA_OK) status = fatoora_invoice_signer_new(certificate, key, &signer, error);
    for (size_t i = 0; i < count && status == FATOORA_OK; i++) {
        FatooraSignedInvoice *invoice = NULL;
        FatooraValidationResponse *response = NULL;
        status = fatoora_invoice_signer_sign(signer, samples[i], &invoice, error);
        if (status == FATOORA_OK) status = fatoora_zatca_client_check_invoice_compliance(client, invoice, compliance, &response, error);
        if (status == FATOORA_OK) status = fatoora_validation_response_ensure_accepted(response, error);
        fatoora_validation_response_free(response);
        fatoora_signed_invoice_free(invoice);
    }
    if (status == FATOORA_OK) status = fatoora_zatca_client_request_production_csid(client, compliance, out, error);
    fatoora_invoice_signer_free(signer);
    fatoora_certificate_free(certificate);
    fatoora_compliance_csid_free(compliance);
    return status;
}
// --8<-- [end:onboard]

// --8<-- [start:signer]
/* Sets *out to a signer for real invoices, with the certificate in the final credentials. */
FatooraStatus create_signer(const FatooraProductionCsid *credentials, const FatooraSigningKey *key,
                            FatooraInvoiceSigner **out, FatooraError **error) {
    FatooraCertificate *certificate = NULL;
    char *expiry = NULL;
    FatooraStatus status = fatoora_production_csid_certificate(credentials, &certificate, error);
    if (status == FATOORA_OK) status = fatoora_certificate_not_after(certificate, &expiry, error);
    if (status == FATOORA_OK) printf("Renew before %s\n", expiry);
    if (status == FATOORA_OK) status = fatoora_invoice_signer_new(certificate, key, out, error);
    fatoora_string_free(expiry);
    fatoora_certificate_free(certificate);
    return status;
}
// --8<-- [end:signer]

// --8<-- [start:clear]
/* Sets *xml to the cleared XML, which is the invoice to give the buyer. NULL means that ZATCA
   accepted the invoice, but did not return it. Look for the cleared invoice in an earlier
   response. Do not give the buyer the XML you sent.
   Free *xml with fatoora_string_free. */
FatooraStatus clear_invoice(const FatooraZatcaClient *client, const FatooraSignedInvoice *invoice,
                            const FatooraProductionCsid *credentials, char **xml, FatooraError **error) {
    FatooraValidationResponse *response = NULL;
    FatooraStatus status = fatoora_zatca_client_clear_standard_invoice(
        client, invoice, credentials, FATOORA_CLEARANCE_ENABLED, "en", &response, error);
    char *encoded = NULL;
    FatooraClearedInvoice *cleared = NULL;
    *xml = NULL;
    if (status == FATOORA_OK) status = fatoora_validation_response_ensure_accepted(response, error);
    if (status == FATOORA_OK)
        status = fatoora_validation_response_cleared_invoice_base64(response, &encoded, error);
    if (status == FATOORA_OK && encoded)
        status = fatoora_validation_response_match_cleared_invoice(response, invoice, &cleared, error);
    if (status == FATOORA_OK && cleared) status = fatoora_cleared_invoice_xml(cleared, xml, error);
    fatoora_cleared_invoice_free(cleared);
    fatoora_string_free(encoded);
    fatoora_validation_response_free(response);
    return status;
}
// --8<-- [end:clear]

// --8<-- [start:clear-or-report]
/* Clears a standard invoice, or reports the same one if ZATCA says that clearance is disabled.
   Check the outcome of *out, and free it with fatoora_validation_response_free. */
FatooraStatus clear_or_report(const FatooraZatcaClient *client, const FatooraSignedInvoice *invoice,
                              const FatooraProductionCsid *credentials, FatooraValidationResponse **out,
                              FatooraError **error) {
    FatooraError *refused = NULL;
    FatooraStatus status = fatoora_zatca_client_clear_standard_invoice(
        client, invoice, credentials, FATOORA_CLEARANCE_ENABLED, "en", out, &refused);
    if (fatoora_error_is_clearance_disabled(refused)) {
        fatoora_error_free(refused);
        return fatoora_zatca_client_report_standard_invoice(client, invoice, credentials, "en", out, error);
    }
    if (error) *error = refused;
    else fatoora_error_free(refused);
    return status;
}
// --8<-- [end:clear-or-report]
