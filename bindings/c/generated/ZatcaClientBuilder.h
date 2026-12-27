#ifndef ZatcaClientBuilder_H
#define ZatcaClientBuilder_H

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include "diplomat_runtime.h"

#include "BindingError.d.h"
#include "Config.d.h"
#include "ZatcaClient.d.h"

#include "ZatcaClientBuilder.d.h"






ZatcaClientBuilder* fatoora_ZatcaClientBuilder_new(const Config* config);

typedef struct fatoora_ZatcaClientBuilder_set_timeout_result {union { BindingError* err;}; bool is_ok;} fatoora_ZatcaClientBuilder_set_timeout_result;
fatoora_ZatcaClientBuilder_set_timeout_result fatoora_ZatcaClientBuilder_set_timeout(ZatcaClientBuilder* self, uint32_t timeout_ms);

typedef struct fatoora_ZatcaClientBuilder_set_connect_timeout_result {union { BindingError* err;}; bool is_ok;} fatoora_ZatcaClientBuilder_set_connect_timeout_result;
fatoora_ZatcaClientBuilder_set_connect_timeout_result fatoora_ZatcaClientBuilder_set_connect_timeout(ZatcaClientBuilder* self, uint32_t timeout_ms);

typedef struct fatoora_ZatcaClientBuilder_set_max_response_bytes_result {union { BindingError* err;}; bool is_ok;} fatoora_ZatcaClientBuilder_set_max_response_bytes_result;
fatoora_ZatcaClientBuilder_set_max_response_bytes_result fatoora_ZatcaClientBuilder_set_max_response_bytes(ZatcaClientBuilder* self, uint32_t bytes);

typedef struct fatoora_ZatcaClientBuilder_set_endpoint_result {union { BindingError* err;}; bool is_ok;} fatoora_ZatcaClientBuilder_set_endpoint_result;
fatoora_ZatcaClientBuilder_set_endpoint_result fatoora_ZatcaClientBuilder_set_endpoint(ZatcaClientBuilder* self, DiplomatStringView url);

typedef struct fatoora_ZatcaClientBuilder_set_proxy_result {union { BindingError* err;}; bool is_ok;} fatoora_ZatcaClientBuilder_set_proxy_result;
fatoora_ZatcaClientBuilder_set_proxy_result fatoora_ZatcaClientBuilder_set_proxy(ZatcaClientBuilder* self, DiplomatStringView url);

typedef struct fatoora_ZatcaClientBuilder_disable_proxy_result {union { BindingError* err;}; bool is_ok;} fatoora_ZatcaClientBuilder_disable_proxy_result;
fatoora_ZatcaClientBuilder_disable_proxy_result fatoora_ZatcaClientBuilder_disable_proxy(ZatcaClientBuilder* self);

typedef struct fatoora_ZatcaClientBuilder_disable_sandbox_clearance_result {union { BindingError* err;}; bool is_ok;} fatoora_ZatcaClientBuilder_disable_sandbox_clearance_result;
fatoora_ZatcaClientBuilder_disable_sandbox_clearance_result fatoora_ZatcaClientBuilder_disable_sandbox_clearance(ZatcaClientBuilder* self);

typedef struct fatoora_ZatcaClientBuilder_build_result {union {ZatcaClient* ok; BindingError* err;}; bool is_ok;} fatoora_ZatcaClientBuilder_build_result;
fatoora_ZatcaClientBuilder_build_result fatoora_ZatcaClientBuilder_build(const ZatcaClientBuilder* self);

void fatoora_ZatcaClientBuilder_destroy(ZatcaClientBuilder* self);





#endif // ZatcaClientBuilder_H
