#ifndef PendingXmlSignature_H
#define PendingXmlSignature_H

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include "diplomat_runtime.h"

#include "BindingError.d.h"

#include "PendingXmlSignature.d.h"






DiplomatU8View fatoora_PendingXmlSignature_prehash(const PendingXmlSignature* self);

typedef struct fatoora_PendingXmlSignature_finish_der_result {union { BindingError* err;}; bool is_ok;} fatoora_PendingXmlSignature_finish_der_result;
fatoora_PendingXmlSignature_finish_der_result fatoora_PendingXmlSignature_finish_der(PendingXmlSignature* self, DiplomatU8View signature, DiplomatWrite* write);

typedef struct fatoora_PendingXmlSignature_finish_raw_result {union { BindingError* err;}; bool is_ok;} fatoora_PendingXmlSignature_finish_raw_result;
fatoora_PendingXmlSignature_finish_raw_result fatoora_PendingXmlSignature_finish_raw(PendingXmlSignature* self, DiplomatU8View signature, DiplomatWrite* write);

void fatoora_PendingXmlSignature_destroy(PendingXmlSignature* self);





#endif // PendingXmlSignature_H
