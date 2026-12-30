#ifndef PublicKey_H
#define PublicKey_H

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include "diplomat_runtime.h"

#include "BindingError.d.h"
#include "Bytes.d.h"

#include "PublicKey.d.h"






typedef struct fatoora_PublicKey_from_spki_der_result {union {PublicKey* ok; BindingError* err;}; bool is_ok;} fatoora_PublicKey_from_spki_der_result;
fatoora_PublicKey_from_spki_der_result fatoora_PublicKey_from_spki_der(DiplomatU8View der);

typedef struct fatoora_PublicKey_from_spki_pem_result {union {PublicKey* ok; BindingError* err;}; bool is_ok;} fatoora_PublicKey_from_spki_pem_result;
fatoora_PublicKey_from_spki_pem_result fatoora_PublicKey_from_spki_pem(DiplomatStringView pem);

typedef struct fatoora_PublicKey_from_sec1_result {union {PublicKey* ok; BindingError* err;}; bool is_ok;} fatoora_PublicKey_from_sec1_result;
fatoora_PublicKey_from_sec1_result fatoora_PublicKey_from_sec1(DiplomatU8View point);

Bytes* fatoora_PublicKey_to_spki_der(const PublicKey* self);

typedef struct fatoora_PublicKey_to_spki_pem_result {union { BindingError* err;}; bool is_ok;} fatoora_PublicKey_to_spki_pem_result;
fatoora_PublicKey_to_spki_pem_result fatoora_PublicKey_to_spki_pem(const PublicKey* self, DiplomatWrite* write);

Bytes* fatoora_PublicKey_to_sec1(const PublicKey* self);

void fatoora_PublicKey_destroy(PublicKey* self);





#endif // PublicKey_H
