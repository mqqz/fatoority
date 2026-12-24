#ifndef PendingInvoiceSignature_H
#define PendingInvoiceSignature_H

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include "diplomat_runtime.h"

#include "BindingError.d.h"
#include "SignedInvoice.d.h"

#include "PendingInvoiceSignature.d.h"






DiplomatU8View fatoora_PendingInvoiceSignature_prehash(const PendingInvoiceSignature* self);

typedef struct fatoora_PendingInvoiceSignature_finish_der_result {union {SignedInvoice* ok; BindingError* err;}; bool is_ok;} fatoora_PendingInvoiceSignature_finish_der_result;
fatoora_PendingInvoiceSignature_finish_der_result fatoora_PendingInvoiceSignature_finish_der(PendingInvoiceSignature* self, DiplomatU8View signature);

typedef struct fatoora_PendingInvoiceSignature_finish_raw_result {union {SignedInvoice* ok; BindingError* err;}; bool is_ok;} fatoora_PendingInvoiceSignature_finish_raw_result;
fatoora_PendingInvoiceSignature_finish_raw_result fatoora_PendingInvoiceSignature_finish_raw(PendingInvoiceSignature* self, DiplomatU8View signature);

void fatoora_PendingInvoiceSignature_destroy(PendingInvoiceSignature* self);





#endif // PendingInvoiceSignature_H
