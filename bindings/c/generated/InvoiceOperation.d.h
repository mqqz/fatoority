#ifndef InvoiceOperation_D_H
#define InvoiceOperation_D_H

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include "diplomat_runtime.h"





typedef enum InvoiceOperation {
  InvoiceOperation_Reporting = 0,
  InvoiceOperation_Clearance = 1,
  InvoiceOperation_Compliance = 2,
  InvoiceOperation_StandardReporting = 3,
} InvoiceOperation;

typedef struct InvoiceOperation_option {union { InvoiceOperation ok; }; bool is_ok; } InvoiceOperation_option;



#endif // InvoiceOperation_D_H
