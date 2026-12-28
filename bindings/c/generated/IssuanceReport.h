#ifndef IssuanceReport_H
#define IssuanceReport_H

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include "diplomat_runtime.h"

#include "BindingError.d.h"
#include "IssuanceOutcome.d.h"
#include "ZatcaFinding.d.h"
#include "ZatcaValidationReport.d.h"

#include "IssuanceReport.d.h"






IssuanceOutcome fatoora_IssuanceReport_outcome(const IssuanceReport* self);

ZatcaValidationReport* fatoora_IssuanceReport_profile_report(const IssuanceReport* self);

size_t fatoora_IssuanceReport_additional_findings_len(const IssuanceReport* self);

typedef struct fatoora_IssuanceReport_additional_finding_result {union {ZatcaFinding* ok; BindingError* err;}; bool is_ok;} fatoora_IssuanceReport_additional_finding_result;
fatoora_IssuanceReport_additional_finding_result fatoora_IssuanceReport_additional_finding(const IssuanceReport* self, size_t index);

typedef struct fatoora_IssuanceReport_to_json_result {union { BindingError* err;}; bool is_ok;} fatoora_IssuanceReport_to_json_result;
fatoora_IssuanceReport_to_json_result fatoora_IssuanceReport_to_json(const IssuanceReport* self, DiplomatWrite* write);

void fatoora_IssuanceReport_destroy(IssuanceReport* self);





#endif // IssuanceReport_H
