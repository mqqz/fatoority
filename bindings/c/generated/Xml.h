#ifndef Xml_H
#define Xml_H

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include "diplomat_runtime.h"

#include "BindingError.d.h"
#include "Certificate.d.h"
#include "PendingXmlSignature.d.h"
#include "ZatcaValidationReport.d.h"

#include "Xml.d.h"






typedef struct fatoora_Xml_begin_signing_result {union {PendingXmlSignature* ok; BindingError* err;}; bool is_ok;} fatoora_Xml_begin_signing_result;
fatoora_Xml_begin_signing_result fatoora_Xml_begin_signing(DiplomatStringView xml, const Certificate* certificate);

typedef struct fatoora_Xml_begin_signing_at_result {union {PendingXmlSignature* ok; BindingError* err;}; bool is_ok;} fatoora_Xml_begin_signing_at_result;
fatoora_Xml_begin_signing_at_result fatoora_Xml_begin_signing_at(DiplomatStringView xml, const Certificate* certificate, DiplomatStringView signing_time);

typedef struct fatoora_Xml_validate_zatca_result {union {ZatcaValidationReport* ok; BindingError* err;}; bool is_ok;} fatoora_Xml_validate_zatca_result;
fatoora_Xml_validate_zatca_result fatoora_Xml_validate_zatca(DiplomatStringView xml, OptionStringView options_json);

typedef struct fatoora_Xml_validate_zatca_with_previous_invoice_hash_result {union {ZatcaValidationReport* ok; BindingError* err;}; bool is_ok;} fatoora_Xml_validate_zatca_with_previous_invoice_hash_result;
fatoora_Xml_validate_zatca_with_previous_invoice_hash_result fatoora_Xml_validate_zatca_with_previous_invoice_hash(DiplomatStringView xml, OptionStringView previous_invoice_hash, OptionStringView evaluated_at);

typedef struct fatoora_Xml_validate_result {union {bool ok; BindingError* err;}; bool is_ok;} fatoora_Xml_validate_result;
fatoora_Xml_validate_result fatoora_Xml_validate(DiplomatStringView xml);

typedef struct fatoora_Xml_compute_invoice_hash_result {union { BindingError* err;}; bool is_ok;} fatoora_Xml_compute_invoice_hash_result;
fatoora_Xml_compute_invoice_hash_result fatoora_Xml_compute_invoice_hash(DiplomatStringView xml, DiplomatWrite* write);

typedef struct fatoora_Xml_hash_result {union { BindingError* err;}; bool is_ok;} fatoora_Xml_hash_result;
fatoora_Xml_hash_result fatoora_Xml_hash(DiplomatStringView xml, DiplomatWrite* write);

void fatoora_Xml_destroy(Xml* self);





#endif // Xml_H
