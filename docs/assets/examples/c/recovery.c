#include "fatoora.h"
#include <stdio.h>
#include <string.h>

// --8<-- [start:store]
/* Keeps an answer. A database row with three columns works as well. */
static bool store(FatooraInvoiceOperation operation, uint16_t status, const uint8_t *body, size_t body_len) {
    FILE *file = fopen("response.body", "wb");
    if (!file) return false;
    bool written = fwrite(body, 1, body_len, file) == body_len;
    if (fclose(file) || !written) return false;
    file = fopen("response.txt", "w");
    if (!file) return false;
    /* The numbers of the operations never change. */
    written = fprintf(file, "%d %d", (int)operation, (int)status) > 0;
    return !fclose(file) && written;
}

/* Reads the answer again. This needs no client, invoice or credentials. */
static FatooraStatus load(FILE *details, FatooraValidationResponse **out, FatooraError **error) {
    int operation = -1, status = 0;
    static uint8_t body[1024 * 1024];
    size_t body_len = 0;
    bool complete = false;
    FILE *file = fopen("response.body", "rb");
    if (file) {
        body_len = fread(body, 1, sizeof body, file);
        /* A cut body can still decode, without the cleared invoice at its end. */
        complete = fgetc(file) == EOF && !ferror(file);
        fclose(file);
    }
    if (!complete || fscanf(details, "%d %d", &operation, &status) != 2) return FATOORA_IO;
    if (status < 0 || status > UINT16_MAX) return FATOORA_IO;
    return fatoora_validation_response_decode_response(
        (FatooraInvoiceOperation)operation, (uint16_t)status, body, body_len, out, error);
}
// --8<-- [end:store]

int main(void) {
    FILE *details = fopen("response.txt", "r");
    if (!details) {
        /* This is where your HTTP client gets ZATCA's answer. We made this one up. */
        const char *body = "{\"validationResults\": {\"status\": \"WARNING\", \"warningMessages\": [{\"code\": \"BR-KSA-98\"}]}, "
                           "\"reportingStatus\": \"REPORTED\"}";
        if (!store(FATOORA_OPERATION_REPORTING, 200, (const uint8_t *)body, strlen(body))) return 1;
        puts("Stored the answer. Run this again to read it.");
        return 0;
    }
    FatooraError *error = NULL;
    FatooraValidationResponse *response = NULL;
    FatooraInvoiceOutcome outcome = FATOORA_OUTCOME_UNKNOWN;
    FatooraStatus status = load(details, &response, &error);
    fclose(details);
    if (status == FATOORA_OK) status = fatoora_validation_response_outcome(response, &outcome, &error);
    if (status == FATOORA_OK) puts(outcome == FATOORA_OUTCOME_ACCEPTED ? "Outcome: accepted" : "Outcome: not accepted");
    else fprintf(stderr, "Error %d: %s\n", (int)status, error ? fatoora_error_message(error) : "cannot read the files");
    fatoora_validation_response_free(response);
    fatoora_error_free(error);
    return status == FATOORA_OK ? 0 : 1;
}
