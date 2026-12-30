#ifndef RenewalOutcome_H
#define RenewalOutcome_H

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include "diplomat_runtime.h"

#include "BindingError.d.h"
#include "ComplianceCsid.d.h"
#include "Environment.d.h"
#include "HttpResponse.d.h"
#include "ProductionCsid.d.h"

#include "RenewalOutcome.d.h"






typedef struct fatoora_RenewalOutcome_decode_response_result {union {RenewalOutcome* ok; BindingError* err;}; bool is_ok;} fatoora_RenewalOutcome_decode_response_result;
fatoora_RenewalOutcome_decode_response_result fatoora_RenewalOutcome_decode_response(Environment environment, const HttpResponse* response);

typedef struct fatoora_RenewalOutcome_compliance_csid_result {union {ComplianceCsid* ok; BindingError* err;}; bool is_ok;} fatoora_RenewalOutcome_compliance_csid_result;
fatoora_RenewalOutcome_compliance_csid_result fatoora_RenewalOutcome_compliance_csid(const RenewalOutcome* self);

typedef struct fatoora_RenewalOutcome_production_csid_result {union {ProductionCsid* ok; BindingError* err;}; bool is_ok;} fatoora_RenewalOutcome_production_csid_result;
fatoora_RenewalOutcome_production_csid_result fatoora_RenewalOutcome_production_csid(const RenewalOutcome* self);

void fatoora_RenewalOutcome_destroy(RenewalOutcome* self);





#endif // RenewalOutcome_H
