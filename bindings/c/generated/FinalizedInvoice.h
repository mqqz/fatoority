#ifndef FinalizedInvoice_H
#define FinalizedInvoice_H

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include "diplomat_runtime.h"

#include "BindingError.d.h"
#include "Certificate.d.h"
#include "ChainPosition.d.h"
#include "InvoiceData.d.h"
#include "InvoiceTotals.d.h"
#include "PendingInvoiceSignature.d.h"

#include "FinalizedInvoice.d.h"






typedef struct fatoora_FinalizedInvoice_from_xml_result {union {FinalizedInvoice* ok; BindingError* err;}; bool is_ok;} fatoora_FinalizedInvoice_from_xml_result;
fatoora_FinalizedInvoice_from_xml_result fatoora_FinalizedInvoice_from_xml(DiplomatStringView value);

typedef struct fatoora_FinalizedInvoice_from_file_result {union {FinalizedInvoice* ok; BindingError* err;}; bool is_ok;} fatoora_FinalizedInvoice_from_file_result;
fatoora_FinalizedInvoice_from_file_result fatoora_FinalizedInvoice_from_file(DiplomatStringView value);

typedef struct fatoora_FinalizedInvoice_data_result {union {InvoiceData* ok; BindingError* err;}; bool is_ok;} fatoora_FinalizedInvoice_data_result;
fatoora_FinalizedInvoice_data_result fatoora_FinalizedInvoice_data(const FinalizedInvoice* self);

typedef struct fatoora_FinalizedInvoice_totals_result {union {InvoiceTotals* ok; BindingError* err;}; bool is_ok;} fatoora_FinalizedInvoice_totals_result;
fatoora_FinalizedInvoice_totals_result fatoora_FinalizedInvoice_totals(const FinalizedInvoice* self);

typedef struct fatoora_FinalizedInvoice_ensure_chain_position_result {union { BindingError* err;}; bool is_ok;} fatoora_FinalizedInvoice_ensure_chain_position_result;
fatoora_FinalizedInvoice_ensure_chain_position_result fatoora_FinalizedInvoice_ensure_chain_position(const FinalizedInvoice* self, const ChainPosition* position);

typedef struct fatoora_FinalizedInvoice_compute_invoice_hash_result {union { BindingError* err;}; bool is_ok;} fatoora_FinalizedInvoice_compute_invoice_hash_result;
fatoora_FinalizedInvoice_compute_invoice_hash_result fatoora_FinalizedInvoice_compute_invoice_hash(const FinalizedInvoice* self, DiplomatWrite* write);

typedef struct fatoora_FinalizedInvoice_hash_result {union { BindingError* err;}; bool is_ok;} fatoora_FinalizedInvoice_hash_result;
fatoora_FinalizedInvoice_hash_result fatoora_FinalizedInvoice_hash(const FinalizedInvoice* self, DiplomatWrite* write);

typedef struct fatoora_FinalizedInvoice_xml_result {union { BindingError* err;}; bool is_ok;} fatoora_FinalizedInvoice_xml_result;
fatoora_FinalizedInvoice_xml_result fatoora_FinalizedInvoice_xml(const FinalizedInvoice* self, DiplomatWrite* write);

typedef struct fatoora_FinalizedInvoice_begin_signing_result {union {PendingInvoiceSignature* ok; BindingError* err;}; bool is_ok;} fatoora_FinalizedInvoice_begin_signing_result;
fatoora_FinalizedInvoice_begin_signing_result fatoora_FinalizedInvoice_begin_signing(const FinalizedInvoice* self, const Certificate* certificate);

typedef struct fatoora_FinalizedInvoice_begin_signing_at_result {union {PendingInvoiceSignature* ok; BindingError* err;}; bool is_ok;} fatoora_FinalizedInvoice_begin_signing_at_result;
fatoora_FinalizedInvoice_begin_signing_at_result fatoora_FinalizedInvoice_begin_signing_at(const FinalizedInvoice* self, const Certificate* certificate, DiplomatStringView signing_time);

void fatoora_FinalizedInvoice_destroy(FinalizedInvoice* self);





#endif // FinalizedInvoice_H
