#include "fatoora.h"
#include <stdio.h>
#include <string.h>

// --8<-- [start:store]
/* Keeps an answer, also one that broke off or is too large. A database row with six columns works as well. */
static bool store(FatooraInvoiceOperation operation, const FatooraHttpResponse *response) {
    bool complete = false, written = false, too_large = false, has_wait = false;
    uint16_t status = 0;
    uint32_t limit = 0, wait = 0;
    FatooraBytes *body = NULL;
    FatooraBytesView view;
    if (fatoora_http_response_is_complete(response, &complete, NULL) != FATOORA_OK) return false;
    if (fatoora_http_response_status(response, &status, NULL) != FATOORA_OK) return false;
    if (fatoora_http_response_exceeded_limit(response, &limit, &too_large, NULL) != FATOORA_OK) return false;
    if (fatoora_http_response_retry_after_seconds(response, &wait, &has_wait, NULL) != FATOORA_OK) return false;
    if (fatoora_http_response_body(response, &body, NULL) != FATOORA_OK) return false;
    FILE *file = fopen("response.body", "wb");
    if (file) {
        written = fatoora_bytes_as_slice(body, &view, NULL) == FATOORA_OK &&
                  fwrite(view.data, 1, view.len, file) == view.len;
        written = !fclose(file) && written;
    }
    fatoora_bytes_free(body);
    file = written ? fopen("response.txt", "w") : NULL;
    if (!file) return false;
    /* The numbers of the operations never change. -1 is a value that the response does not have. */
    written = fprintf(file, "%d %d %d %lld %lld", (int)operation, (int)status, complete,
                      too_large ? (long long)limit : -1, has_wait ? (long long)wait : -1) > 0;
    return !fclose(file) && written;
}

/* Reads the answer again. This needs no client, invoice or credentials. An incomplete answer
   gives the same kind of error as before, and never the outcome of the part that arrived. */
static FatooraStatus load(FILE *details, FatooraValidationResponse **out, FatooraError **error) {
    int operation = -1, status = 0, complete = 0;
    long long limit = -1, wait = -1;
    char seconds[24];
    static uint8_t body[1024 * 1024];
    size_t body_len = 0;
    bool whole_file = false;
    FatooraHttpResponse *response = NULL;
    FILE *file = fopen("response.body", "rb");
    if (file) {
        body_len = fread(body, 1, sizeof body, file);
        /* A cut body can still decode, without the cleared invoice at its end. */
        whole_file = fgetc(file) == EOF && !ferror(file);
        fclose(file);
    }
    if (!whole_file ||
        fscanf(details, "%d %d %d %lld %lld", &operation, &status, &complete, &limit, &wait) != 5) return FATOORA_IO;
    if (status < 0 || status > UINT16_MAX || limit > UINT32_MAX || wait > UINT32_MAX) return FATOORA_IO;
    FatooraStatus result = fatoora_http_response_new((uint16_t)status, body, body_len, &response, error);
    /* An error keeps how long the server asked you to wait. */
    if (result == FATOORA_OK && wait >= 0) {
        snprintf(seconds, sizeof seconds, "%lld", wait);
        result = fatoora_http_response_add_header(response, "Retry-After", seconds, error);
    }
    if (result == FATOORA_OK && limit >= 0) result = fatoora_http_response_mark_too_large(response, (uint32_t)limit, error);
    else if (result == FATOORA_OK && !complete) result = fatoora_http_response_mark_incomplete(response, error);
    if (result == FATOORA_OK) {
        result = fatoora_validation_response_decode_response(
            (FatooraInvoiceOperation)operation, response, out, error);
    }
    fatoora_http_response_free(response);
    return result;
}
// --8<-- [end:store]

static const char *outcome_name(FatooraInvoiceOutcome outcome) {
    switch (outcome) {
        case FATOORA_OUTCOME_ACCEPTED: return "accepted";
        case FATOORA_OUTCOME_DUPLICATE: return "duplicate"; /* ZATCA already has it: treat it as accepted. */
        case FATOORA_OUTCOME_REJECTED: return "rejected";
        default: return "unknown";
    }
}

int main(void) {
    FILE *details = fopen("response.txt", "r");
    if (!details) {
        /* fatoora_zatca_client_send_invoice_request gives you ZATCA's answer. We made this one up. */
        const char *body = "{\"validationResults\": {\"status\": \"WARNING\", \"warningMessages\": [{\"code\": \"BR-KSA-98\"}]}, "
                           "\"reportingStatus\": \"REPORTED\"}";
        FatooraHttpResponse *answer = NULL;
        bool stored = fatoora_http_response_new(200, (const uint8_t *)body, strlen(body), &answer, NULL) == FATOORA_OK &&
                      store(FATOORA_OPERATION_REPORTING, answer);
        fatoora_http_response_free(answer);
        if (!stored) return 1;
        puts("Stored the answer. Run this again to read it.");
        return 0;
    }
    FatooraError *error = NULL;
    FatooraValidationResponse *response = NULL;
    FatooraInvoiceOutcome outcome = FATOORA_OUTCOME_UNKNOWN;
    FatooraStatus status = load(details, &response, &error);
    fclose(details);
    if (status == FATOORA_OK) status = fatoora_validation_response_outcome(response, &outcome, &error);
    if (status == FATOORA_OK) printf("Outcome: %s\n", outcome_name(outcome));
    else fprintf(stderr, "Error %d: %s\n", (int)status, error ? fatoora_error_message(error) : "cannot read the files");
    fatoora_validation_response_free(response);
    fatoora_error_free(error);
    return status == FATOORA_OK ? 0 : 1;
}
