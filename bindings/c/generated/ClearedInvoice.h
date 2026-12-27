#ifndef ClearedInvoice_H
#define ClearedInvoice_H

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include "diplomat_runtime.h"

#include "BindingError.d.h"
#include "Certificate.d.h"

#include "ClearedInvoice.d.h"






typedef struct fatoora_ClearedInvoice_xml_result {union { BindingError* err;}; bool is_ok;} fatoora_ClearedInvoice_xml_result;
fatoora_ClearedInvoice_xml_result fatoora_ClearedInvoice_xml(const ClearedInvoice* self, DiplomatWrite* write);

typedef struct fatoora_ClearedInvoice_uuid_result {union { BindingError* err;}; bool is_ok;} fatoora_ClearedInvoice_uuid_result;
fatoora_ClearedInvoice_uuid_result fatoora_ClearedInvoice_uuid(const ClearedInvoice* self, DiplomatWrite* write);

typedef struct fatoora_ClearedInvoice_invoice_hash_result {union { BindingError* err;}; bool is_ok;} fatoora_ClearedInvoice_invoice_hash_result;
fatoora_ClearedInvoice_invoice_hash_result fatoora_ClearedInvoice_invoice_hash(const ClearedInvoice* self, DiplomatWrite* write);

typedef struct fatoora_ClearedInvoice_qr_code_result {union { BindingError* err;}; bool is_ok;} fatoora_ClearedInvoice_qr_code_result;
fatoora_ClearedInvoice_qr_code_result fatoora_ClearedInvoice_qr_code(const ClearedInvoice* self, DiplomatWrite* write);

typedef struct fatoora_ClearedInvoice_verify_signature_result {union { BindingError* err;}; bool is_ok;} fatoora_ClearedInvoice_verify_signature_result;
fatoora_ClearedInvoice_verify_signature_result fatoora_ClearedInvoice_verify_signature(const ClearedInvoice* self);

typedef struct fatoora_ClearedInvoice_signer_certificate_result {union {Certificate* ok; BindingError* err;}; bool is_ok;} fatoora_ClearedInvoice_signer_certificate_result;
fatoora_ClearedInvoice_signer_certificate_result fatoora_ClearedInvoice_signer_certificate(const ClearedInvoice* self);

void fatoora_ClearedInvoice_destroy(ClearedInvoice* self);





#endif // ClearedInvoice_H
