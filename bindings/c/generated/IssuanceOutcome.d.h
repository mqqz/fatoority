#ifndef IssuanceOutcome_D_H
#define IssuanceOutcome_D_H

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include "diplomat_runtime.h"





typedef enum IssuanceOutcome {
  IssuanceOutcome_Incomplete = 0,
  IssuanceOutcome_Passed = 1,
  IssuanceOutcome_Rejected = 2,
} IssuanceOutcome;

typedef struct IssuanceOutcome_option {union { IssuanceOutcome ok; }; bool is_ok; } IssuanceOutcome_option;



#endif // IssuanceOutcome_D_H
