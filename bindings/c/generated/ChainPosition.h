#ifndef ChainPosition_H
#define ChainPosition_H

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include "diplomat_runtime.h"

#include "BindingError.d.h"
#include "FinalizedInvoice.d.h"
#include "SignedInvoice.d.h"

#include "ChainPosition.d.h"






ChainPosition* fatoora_ChainPosition_first(void);

typedef struct fatoora_ChainPosition_after_result {union {ChainPosition* ok; BindingError* err;}; bool is_ok;} fatoora_ChainPosition_after_result;
fatoora_ChainPosition_after_result fatoora_ChainPosition_after(uint64_t previous_counter, DiplomatStringView previous_hash);

typedef struct fatoora_ChainPosition_after_invoice_result {union {ChainPosition* ok; BindingError* err;}; bool is_ok;} fatoora_ChainPosition_after_invoice_result;
fatoora_ChainPosition_after_invoice_result fatoora_ChainPosition_after_invoice(const SignedInvoice* previous);

uint64_t fatoora_ChainPosition_invoice_counter(const ChainPosition* self);

typedef struct fatoora_ChainPosition_previous_invoice_hash_result {union { BindingError* err;}; bool is_ok;} fatoora_ChainPosition_previous_invoice_hash_result;
fatoora_ChainPosition_previous_invoice_hash_result fatoora_ChainPosition_previous_invoice_hash(const ChainPosition* self, DiplomatWrite* write);

typedef struct fatoora_ChainPosition_check_finalized_result {union { BindingError* err;}; bool is_ok;} fatoora_ChainPosition_check_finalized_result;
fatoora_ChainPosition_check_finalized_result fatoora_ChainPosition_check_finalized(const ChainPosition* self, const FinalizedInvoice* invoice);

typedef struct fatoora_ChainPosition_check_signed_result {union { BindingError* err;}; bool is_ok;} fatoora_ChainPosition_check_signed_result;
fatoora_ChainPosition_check_signed_result fatoora_ChainPosition_check_signed(const ChainPosition* self, const SignedInvoice* invoice);

void fatoora_ChainPosition_destroy(ChainPosition* self);





#endif // ChainPosition_H
