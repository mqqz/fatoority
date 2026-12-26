#ifndef RenewalRequest_H
#define RenewalRequest_H

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include "diplomat_runtime.h"

#include "BindingError.d.h"
#include "Bytes.d.h"
#include "Environment.d.h"
#include "HttpResponse.d.h"
#include "RenewalOutcome.d.h"

#include "RenewalRequest.d.h"






typedef struct fatoora_RenewalRequest_method_result {union { BindingError* err;}; bool is_ok;} fatoora_RenewalRequest_method_result;
fatoora_RenewalRequest_method_result fatoora_RenewalRequest_method(const RenewalRequest* self, DiplomatWrite* write);

typedef struct fatoora_RenewalRequest_url_result {union { BindingError* err;}; bool is_ok;} fatoora_RenewalRequest_url_result;
fatoora_RenewalRequest_url_result fatoora_RenewalRequest_url(const RenewalRequest* self, DiplomatWrite* write);

typedef struct fatoora_RenewalRequest_headers_json_result {union { BindingError* err;}; bool is_ok;} fatoora_RenewalRequest_headers_json_result;
fatoora_RenewalRequest_headers_json_result fatoora_RenewalRequest_headers_json(const RenewalRequest* self, DiplomatWrite* write);

typedef struct fatoora_RenewalRequest_body_result {union {Bytes* ok; BindingError* err;}; bool is_ok;} fatoora_RenewalRequest_body_result;
fatoora_RenewalRequest_body_result fatoora_RenewalRequest_body(const RenewalRequest* self);

typedef struct fatoora_RenewalRequest_env_result {union {Environment ok; BindingError* err;}; bool is_ok;} fatoora_RenewalRequest_env_result;
fatoora_RenewalRequest_env_result fatoora_RenewalRequest_env(const RenewalRequest* self);

typedef struct fatoora_RenewalRequest_decode_result {union {RenewalOutcome* ok; BindingError* err;}; bool is_ok;} fatoora_RenewalRequest_decode_result;
fatoora_RenewalRequest_decode_result fatoora_RenewalRequest_decode(const RenewalRequest* self, uint16_t status, DiplomatU8View body);

typedef struct fatoora_RenewalRequest_decode_response_result {union {RenewalOutcome* ok; BindingError* err;}; bool is_ok;} fatoora_RenewalRequest_decode_response_result;
fatoora_RenewalRequest_decode_response_result fatoora_RenewalRequest_decode_response(const RenewalRequest* self, const HttpResponse* response);

void fatoora_RenewalRequest_destroy(RenewalRequest* self);





#endif // RenewalRequest_H
