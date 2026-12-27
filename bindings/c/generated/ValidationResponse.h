#ifndef ValidationResponse_H
#define ValidationResponse_H

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include "diplomat_runtime.h"

#include "BindingError.d.h"
#include "ClearanceStatus.d.h"
#include "ClearedInvoice.d.h"
#include "HttpResponse.d.h"
#include "InvoiceOperation.d.h"
#include "InvoiceOutcome.d.h"
#include "ReportingStatus.d.h"
#include "SignedInvoice.d.h"
#include "ValidationResults.d.h"

#include "ValidationResponse.d.h"






typedef struct fatoora_ValidationResponse_decode_response_result {union {ValidationResponse* ok; BindingError* err;}; bool is_ok;} fatoora_ValidationResponse_decode_response_result;
fatoora_ValidationResponse_decode_response_result fatoora_ValidationResponse_decode_response(InvoiceOperation operation, uint16_t status, DiplomatU8View body);

typedef struct fatoora_ValidationResponse_decode_http_response_result {union {ValidationResponse* ok; BindingError* err;}; bool is_ok;} fatoora_ValidationResponse_decode_http_response_result;
fatoora_ValidationResponse_decode_http_response_result fatoora_ValidationResponse_decode_http_response(InvoiceOperation operation, const HttpResponse* response);

typedef struct fatoora_ValidationResponse_http_status_result {union {uint16_t ok; }; bool is_ok;} fatoora_ValidationResponse_http_status_result;
fatoora_ValidationResponse_http_status_result fatoora_ValidationResponse_http_status(const ValidationResponse* self);

InvoiceOutcome fatoora_ValidationResponse_outcome(const ValidationResponse* self);

bool fatoora_ValidationResponse_should_resend_to_confirm(const ValidationResponse* self);

typedef struct fatoora_ValidationResponse_ensure_accepted_result {union { BindingError* err;}; bool is_ok;} fatoora_ValidationResponse_ensure_accepted_result;
fatoora_ValidationResponse_ensure_accepted_result fatoora_ValidationResponse_ensure_accepted(const ValidationResponse* self);

typedef struct fatoora_ValidationResponse_match_cleared_invoice_result {union {ClearedInvoice* ok; BindingError* err;}; bool is_ok;} fatoora_ValidationResponse_match_cleared_invoice_result;
fatoora_ValidationResponse_match_cleared_invoice_result fatoora_ValidationResponse_match_cleared_invoice(const ValidationResponse* self, const SignedInvoice* submitted);

bool fatoora_ValidationResponse_cleared_invoice_xml_present(const ValidationResponse* self);

typedef struct fatoora_ValidationResponse_cleared_invoice_xml_result {union { BindingError* err;}; bool is_ok;} fatoora_ValidationResponse_cleared_invoice_xml_result;
fatoora_ValidationResponse_cleared_invoice_xml_result fatoora_ValidationResponse_cleared_invoice_xml(const ValidationResponse* self, DiplomatWrite* write);

typedef struct fatoora_ValidationResponse_validation_results_result {union {ValidationResults* ok; BindingError* err;}; bool is_ok;} fatoora_ValidationResponse_validation_results_result;
fatoora_ValidationResponse_validation_results_result fatoora_ValidationResponse_validation_results(const ValidationResponse* self);

typedef struct fatoora_ValidationResponse_cleared_invoice_base64_result { bool is_ok;} fatoora_ValidationResponse_cleared_invoice_base64_result;
fatoora_ValidationResponse_cleared_invoice_base64_result fatoora_ValidationResponse_cleared_invoice_base64(const ValidationResponse* self, DiplomatWrite* write);

typedef struct fatoora_ValidationResponse_reporting_status_result {union {ReportingStatus ok; }; bool is_ok;} fatoora_ValidationResponse_reporting_status_result;
fatoora_ValidationResponse_reporting_status_result fatoora_ValidationResponse_reporting_status(const ValidationResponse* self);

typedef struct fatoora_ValidationResponse_reporting_status_raw_result { bool is_ok;} fatoora_ValidationResponse_reporting_status_raw_result;
fatoora_ValidationResponse_reporting_status_raw_result fatoora_ValidationResponse_reporting_status_raw(const ValidationResponse* self, DiplomatWrite* write);

typedef struct fatoora_ValidationResponse_clearance_status_result {union {ClearanceStatus ok; }; bool is_ok;} fatoora_ValidationResponse_clearance_status_result;
fatoora_ValidationResponse_clearance_status_result fatoora_ValidationResponse_clearance_status(const ValidationResponse* self);

typedef struct fatoora_ValidationResponse_clearance_status_raw_result { bool is_ok;} fatoora_ValidationResponse_clearance_status_raw_result;
fatoora_ValidationResponse_clearance_status_raw_result fatoora_ValidationResponse_clearance_status_raw(const ValidationResponse* self, DiplomatWrite* write);

typedef struct fatoora_ValidationResponse_qr_seller_status_result { bool is_ok;} fatoora_ValidationResponse_qr_seller_status_result;
fatoora_ValidationResponse_qr_seller_status_result fatoora_ValidationResponse_qr_seller_status(const ValidationResponse* self, DiplomatWrite* write);

typedef struct fatoora_ValidationResponse_qr_buyer_status_result { bool is_ok;} fatoora_ValidationResponse_qr_buyer_status_result;
fatoora_ValidationResponse_qr_buyer_status_result fatoora_ValidationResponse_qr_buyer_status(const ValidationResponse* self, DiplomatWrite* write);

void fatoora_ValidationResponse_destroy(ValidationResponse* self);





#endif // ValidationResponse_H
