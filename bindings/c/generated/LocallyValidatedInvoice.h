#ifndef LocallyValidatedInvoice_H
#define LocallyValidatedInvoice_H

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include "diplomat_runtime.h"

#include "BindingError.d.h"
#include "SignedInvoice.d.h"
#include "ZatcaFinding.d.h"
#include "ZatcaValidationReport.d.h"

#include "LocallyValidatedInvoice.d.h"






SignedInvoice* fatoora_LocallyValidatedInvoice_invoice(const LocallyValidatedInvoice* self);

ZatcaValidationReport* fatoora_LocallyValidatedInvoice_report(const LocallyValidatedInvoice* self);

size_t fatoora_LocallyValidatedInvoice_warnings_len(const LocallyValidatedInvoice* self);

typedef struct fatoora_LocallyValidatedInvoice_warning_result {union {ZatcaFinding* ok; BindingError* err;}; bool is_ok;} fatoora_LocallyValidatedInvoice_warning_result;
fatoora_LocallyValidatedInvoice_warning_result fatoora_LocallyValidatedInvoice_warning(const LocallyValidatedInvoice* self, size_t index);

void fatoora_LocallyValidatedInvoice_destroy(LocallyValidatedInvoice* self);





#endif // LocallyValidatedInvoice_H
