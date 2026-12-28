#ifndef HttpResponse_H
#define HttpResponse_H

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include "diplomat_runtime.h"

#include "BindingError.d.h"
#include "Bytes.d.h"

#include "HttpResponse.d.h"






typedef struct fatoora_HttpResponse_new_result {union {HttpResponse* ok; BindingError* err;}; bool is_ok;} fatoora_HttpResponse_new_result;
fatoora_HttpResponse_new_result fatoora_HttpResponse_new(uint16_t status, DiplomatU8View body);

typedef struct fatoora_HttpResponse_add_header_result {union { BindingError* err;}; bool is_ok;} fatoora_HttpResponse_add_header_result;
fatoora_HttpResponse_add_header_result fatoora_HttpResponse_add_header(HttpResponse* self, DiplomatStringView name, DiplomatStringView value);

typedef struct fatoora_HttpResponse_mark_incomplete_result {union { BindingError* err;}; bool is_ok;} fatoora_HttpResponse_mark_incomplete_result;
fatoora_HttpResponse_mark_incomplete_result fatoora_HttpResponse_mark_incomplete(HttpResponse* self);

typedef struct fatoora_HttpResponse_mark_too_large_result {union { BindingError* err;}; bool is_ok;} fatoora_HttpResponse_mark_too_large_result;
fatoora_HttpResponse_mark_too_large_result fatoora_HttpResponse_mark_too_large(HttpResponse* self, uint32_t limit);

uint16_t fatoora_HttpResponse_status(const HttpResponse* self);

typedef struct fatoora_HttpResponse_headers_json_result {union { BindingError* err;}; bool is_ok;} fatoora_HttpResponse_headers_json_result;
fatoora_HttpResponse_headers_json_result fatoora_HttpResponse_headers_json(const HttpResponse* self, DiplomatWrite* write);

typedef struct fatoora_HttpResponse_header_result { bool is_ok;} fatoora_HttpResponse_header_result;
fatoora_HttpResponse_header_result fatoora_HttpResponse_header(const HttpResponse* self, DiplomatStringView name, DiplomatWrite* write);

typedef struct fatoora_HttpResponse_body_result {union {Bytes* ok; BindingError* err;}; bool is_ok;} fatoora_HttpResponse_body_result;
fatoora_HttpResponse_body_result fatoora_HttpResponse_body(const HttpResponse* self);

bool fatoora_HttpResponse_is_complete(const HttpResponse* self);

typedef struct fatoora_HttpResponse_exceeded_limit_result {union {uint32_t ok; }; bool is_ok;} fatoora_HttpResponse_exceeded_limit_result;
fatoora_HttpResponse_exceeded_limit_result fatoora_HttpResponse_exceeded_limit(const HttpResponse* self);

typedef struct fatoora_HttpResponse_retry_after_seconds_result {union {uint32_t ok; }; bool is_ok;} fatoora_HttpResponse_retry_after_seconds_result;
fatoora_HttpResponse_retry_after_seconds_result fatoora_HttpResponse_retry_after_seconds(const HttpResponse* self);

void fatoora_HttpResponse_destroy(HttpResponse* self);





#endif // HttpResponse_H
