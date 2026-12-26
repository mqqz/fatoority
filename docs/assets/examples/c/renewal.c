#include "fatoora.h"

// --8<-- [start:renew]
/* Signs sample number `index` with the new certificate, or sets *sample to NULL after the last one. */
typedef FatooraStatus (*SignSample)(const FatooraComplianceCsid *compliance, size_t index,
                                    FatooraSignedInvoice **sample, FatooraError **error);

/* Sets *out to the new credentials. Keep using `current` until then. */
FatooraStatus renew(const FatooraZatcaClient *client, const FatooraProductionCsid *current,
                    const FatooraCsr *csr, const char *otp, SignSample sign_sample,
                    FatooraProductionCsid **out, FatooraError **error) {
    FatooraRenewalOutcome *outcome = NULL;
    FatooraComplianceCsid *compliance = NULL;
    FatooraStatus status = fatoora_zatca_client_renew_csid(client, current, csr, otp, NULL, &outcome, error);
    if (status == FATOORA_OK) status = fatoora_renewal_outcome_production_csid(outcome, out, error);
    if (status == FATOORA_OK) status = fatoora_renewal_outcome_compliance_csid(outcome, &compliance, error);
    fatoora_renewal_outcome_free(outcome);
    if (status != FATOORA_OK || compliance == NULL) return status; /* Failed, or already renewed. */

    for (size_t i = 0; status == FATOORA_OK; i++) {
        FatooraSignedInvoice *sample = NULL;
        FatooraValidationResponse *response = NULL;
        status = sign_sample(compliance, i, &sample, error);
        if (status == FATOORA_OK && sample == NULL) break;
        if (status == FATOORA_OK) status = fatoora_zatca_client_check_invoice_compliance(client, sample, compliance, &response, error);
        if (status == FATOORA_OK) status = fatoora_validation_response_ensure_accepted(response, error);
        fatoora_validation_response_free(response);
        fatoora_signed_invoice_free(sample);
    }
    if (status == FATOORA_OK) status = fatoora_zatca_client_request_production_csid(client, compliance, out, error);
    fatoora_compliance_csid_free(compliance);
    return status;
}
// --8<-- [end:renew]
