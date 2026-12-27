#ifndef Certificate_H
#define Certificate_H

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include "diplomat_runtime.h"

#include "BindingError.d.h"
#include "Bytes.d.h"
#include "PublicKey.d.h"

#include "Certificate.d.h"






typedef struct fatoora_Certificate_from_pem_result {union {Certificate* ok; BindingError* err;}; bool is_ok;} fatoora_Certificate_from_pem_result;
fatoora_Certificate_from_pem_result fatoora_Certificate_from_pem(DiplomatStringView pem);

typedef struct fatoora_Certificate_from_der_result {union {Certificate* ok; BindingError* err;}; bool is_ok;} fatoora_Certificate_from_der_result;
fatoora_Certificate_from_der_result fatoora_Certificate_from_der(DiplomatU8View der);

typedef struct fatoora_Certificate_from_binary_security_token_result {union {Certificate* ok; BindingError* err;}; bool is_ok;} fatoora_Certificate_from_binary_security_token_result;
fatoora_Certificate_from_binary_security_token_result fatoora_Certificate_from_binary_security_token(DiplomatStringView token);

Bytes* fatoora_Certificate_to_der(const Certificate* self);

typedef struct fatoora_Certificate_to_pem_result {union { BindingError* err;}; bool is_ok;} fatoora_Certificate_to_pem_result;
fatoora_Certificate_to_pem_result fatoora_Certificate_to_pem(const Certificate* self, DiplomatWrite* write);

typedef struct fatoora_Certificate_subject_result {union { BindingError* err;}; bool is_ok;} fatoora_Certificate_subject_result;
fatoora_Certificate_subject_result fatoora_Certificate_subject(const Certificate* self, DiplomatWrite* write);

typedef struct fatoora_Certificate_issuer_result {union { BindingError* err;}; bool is_ok;} fatoora_Certificate_issuer_result;
fatoora_Certificate_issuer_result fatoora_Certificate_issuer(const Certificate* self, DiplomatWrite* write);

typedef struct fatoora_Certificate_serial_number_result {union { BindingError* err;}; bool is_ok;} fatoora_Certificate_serial_number_result;
fatoora_Certificate_serial_number_result fatoora_Certificate_serial_number(const Certificate* self, DiplomatWrite* write);

typedef struct fatoora_Certificate_not_before_result {union { BindingError* err;}; bool is_ok;} fatoora_Certificate_not_before_result;
fatoora_Certificate_not_before_result fatoora_Certificate_not_before(const Certificate* self, DiplomatWrite* write);

typedef struct fatoora_Certificate_not_after_result {union { BindingError* err;}; bool is_ok;} fatoora_Certificate_not_after_result;
fatoora_Certificate_not_after_result fatoora_Certificate_not_after(const Certificate* self, DiplomatWrite* write);

typedef struct fatoora_Certificate_vat_number_result { bool is_ok;} fatoora_Certificate_vat_number_result;
fatoora_Certificate_vat_number_result fatoora_Certificate_vat_number(const Certificate* self, DiplomatWrite* write);

typedef struct fatoora_Certificate_invoice_types_result { bool is_ok;} fatoora_Certificate_invoice_types_result;
fatoora_Certificate_invoice_types_result fatoora_Certificate_invoice_types(const Certificate* self, DiplomatWrite* write);

bool fatoora_Certificate_permits_standard_invoices(const Certificate* self);

bool fatoora_Certificate_permits_simplified_invoices(const Certificate* self);

Bytes* fatoora_Certificate_public_key_spki_der(const Certificate* self);

typedef struct fatoora_Certificate_public_key_result {union {PublicKey* ok; BindingError* err;}; bool is_ok;} fatoora_Certificate_public_key_result;
fatoora_Certificate_public_key_result fatoora_Certificate_public_key(const Certificate* self);

void fatoora_Certificate_destroy(Certificate* self);





#endif // Certificate_H
