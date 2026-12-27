#ifndef BindingError_H
#define BindingError_H

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include "diplomat_runtime.h"

#include "InvoiceOutcome.d.h"
#include "ZatcaFinding.d.h"
#include "ZatcaValidationReport.d.h"

#include "BindingError.d.h"






int32_t fatoora_BindingError_code(const BindingError* self);

void fatoora_BindingError_message(const BindingError* self, DiplomatWrite* write);

void fatoora_BindingError_details_json(const BindingError* self, DiplomatWrite* write);

ZatcaValidationReport* fatoora_BindingError_issuance_report(const BindingError* self);

size_t fatoora_BindingError_issuance_findings_len(const BindingError* self);

ZatcaFinding* fatoora_BindingError_issuance_finding(const BindingError* self, size_t index);

typedef struct fatoora_BindingError_http_status_result {union {uint16_t ok; }; bool is_ok;} fatoora_BindingError_http_status_result;
fatoora_BindingError_http_status_result fatoora_BindingError_http_status(const BindingError* self);

bool fatoora_BindingError_is_transient(const BindingError* self);

bool fatoora_BindingError_is_unsent(const BindingError* self);

bool fatoora_BindingError_should_resend_to_confirm(const BindingError* self);

bool fatoora_BindingError_is_clearance_disabled(const BindingError* self);

typedef struct fatoora_BindingError_retry_after_seconds_result {union {uint32_t ok; }; bool is_ok;} fatoora_BindingError_retry_after_seconds_result;
fatoora_BindingError_retry_after_seconds_result fatoora_BindingError_retry_after_seconds(const BindingError* self);

typedef struct fatoora_BindingError_outcome_result {union {InvoiceOutcome ok; }; bool is_ok;} fatoora_BindingError_outcome_result;
fatoora_BindingError_outcome_result fatoora_BindingError_outcome(const BindingError* self);

void fatoora_BindingError_destroy(BindingError* self);





#endif // BindingError_H
