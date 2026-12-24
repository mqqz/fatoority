#ifndef PendingCsrSignature_H
#define PendingCsrSignature_H

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include "diplomat_runtime.h"

#include "BindingError.d.h"
#include "Csr.d.h"

#include "PendingCsrSignature.d.h"






DiplomatU8View fatoora_PendingCsrSignature_prehash(const PendingCsrSignature* self);

typedef struct fatoora_PendingCsrSignature_finish_der_result {union {Csr* ok; BindingError* err;}; bool is_ok;} fatoora_PendingCsrSignature_finish_der_result;
fatoora_PendingCsrSignature_finish_der_result fatoora_PendingCsrSignature_finish_der(PendingCsrSignature* self, DiplomatU8View signature);

typedef struct fatoora_PendingCsrSignature_finish_raw_result {union {Csr* ok; BindingError* err;}; bool is_ok;} fatoora_PendingCsrSignature_finish_raw_result;
fatoora_PendingCsrSignature_finish_raw_result fatoora_PendingCsrSignature_finish_raw(PendingCsrSignature* self, DiplomatU8View signature);

void fatoora_PendingCsrSignature_destroy(PendingCsrSignature* self);





#endif // PendingCsrSignature_H
