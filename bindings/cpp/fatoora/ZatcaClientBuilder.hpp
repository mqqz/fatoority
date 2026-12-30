#ifndef fatoora_ZatcaClientBuilder_HPP
#define fatoora_ZatcaClientBuilder_HPP

#include "ZatcaClientBuilder.d.hpp"

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include <memory>
#include <functional>
#include <optional>
#include <cstdlib>
#include "../diplomat_runtime.hpp"
#include "BindingError.hpp"
#include "Config.hpp"
#include "ZatcaClient.hpp"


namespace fatoora {
namespace capi {
    extern "C" {

    fatoora::capi::ZatcaClientBuilder* fatoora_ZatcaClientBuilder_new(const fatoora::capi::Config* config);

    typedef struct fatoora_ZatcaClientBuilder_set_timeout_result {union { fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_ZatcaClientBuilder_set_timeout_result;
    fatoora_ZatcaClientBuilder_set_timeout_result fatoora_ZatcaClientBuilder_set_timeout(fatoora::capi::ZatcaClientBuilder* self, uint32_t timeout_ms);

    typedef struct fatoora_ZatcaClientBuilder_set_connect_timeout_result {union { fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_ZatcaClientBuilder_set_connect_timeout_result;
    fatoora_ZatcaClientBuilder_set_connect_timeout_result fatoora_ZatcaClientBuilder_set_connect_timeout(fatoora::capi::ZatcaClientBuilder* self, uint32_t timeout_ms);

    typedef struct fatoora_ZatcaClientBuilder_set_max_response_bytes_result {union { fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_ZatcaClientBuilder_set_max_response_bytes_result;
    fatoora_ZatcaClientBuilder_set_max_response_bytes_result fatoora_ZatcaClientBuilder_set_max_response_bytes(fatoora::capi::ZatcaClientBuilder* self, uint32_t bytes);

    typedef struct fatoora_ZatcaClientBuilder_set_endpoint_result {union { fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_ZatcaClientBuilder_set_endpoint_result;
    fatoora_ZatcaClientBuilder_set_endpoint_result fatoora_ZatcaClientBuilder_set_endpoint(fatoora::capi::ZatcaClientBuilder* self, diplomat::capi::DiplomatStringView url);

    typedef struct fatoora_ZatcaClientBuilder_set_proxy_result {union { fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_ZatcaClientBuilder_set_proxy_result;
    fatoora_ZatcaClientBuilder_set_proxy_result fatoora_ZatcaClientBuilder_set_proxy(fatoora::capi::ZatcaClientBuilder* self, diplomat::capi::DiplomatStringView url);

    typedef struct fatoora_ZatcaClientBuilder_disable_proxy_result {union { fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_ZatcaClientBuilder_disable_proxy_result;
    fatoora_ZatcaClientBuilder_disable_proxy_result fatoora_ZatcaClientBuilder_disable_proxy(fatoora::capi::ZatcaClientBuilder* self);

    typedef struct fatoora_ZatcaClientBuilder_disable_sandbox_clearance_result {union { fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_ZatcaClientBuilder_disable_sandbox_clearance_result;
    fatoora_ZatcaClientBuilder_disable_sandbox_clearance_result fatoora_ZatcaClientBuilder_disable_sandbox_clearance(fatoora::capi::ZatcaClientBuilder* self);

    typedef struct fatoora_ZatcaClientBuilder_build_result {union {fatoora::capi::ZatcaClient* ok; fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_ZatcaClientBuilder_build_result;
    fatoora_ZatcaClientBuilder_build_result fatoora_ZatcaClientBuilder_build(const fatoora::capi::ZatcaClientBuilder* self);

    void fatoora_ZatcaClientBuilder_destroy(ZatcaClientBuilder* self);

    } // extern "C"
} // namespace capi
} // namespace

inline std::unique_ptr<fatoora::ZatcaClientBuilder> fatoora::ZatcaClientBuilder::new_(const fatoora::Config& config) {
    auto result = fatoora::capi::fatoora_ZatcaClientBuilder_new(config.AsFFI());
    return std::unique_ptr<fatoora::ZatcaClientBuilder>(fatoora::ZatcaClientBuilder::FromFFI(result));
}

inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> fatoora::ZatcaClientBuilder::set_timeout(uint32_t timeout_ms) {
    auto result = fatoora::capi::fatoora_ZatcaClientBuilder_set_timeout(this->AsFFI(),
        timeout_ms);
    return result.is_ok ? diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::monostate>()) : diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> fatoora::ZatcaClientBuilder::set_connect_timeout(uint32_t timeout_ms) {
    auto result = fatoora::capi::fatoora_ZatcaClientBuilder_set_connect_timeout(this->AsFFI(),
        timeout_ms);
    return result.is_ok ? diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::monostate>()) : diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> fatoora::ZatcaClientBuilder::set_max_response_bytes(uint32_t bytes) {
    auto result = fatoora::capi::fatoora_ZatcaClientBuilder_set_max_response_bytes(this->AsFFI(),
        bytes);
    return result.is_ok ? diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::monostate>()) : diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> fatoora::ZatcaClientBuilder::set_endpoint(std::string_view url) {
    auto result = fatoora::capi::fatoora_ZatcaClientBuilder_set_endpoint(this->AsFFI(),
        {url.data(), url.size()});
    return result.is_ok ? diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::monostate>()) : diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> fatoora::ZatcaClientBuilder::set_proxy(std::string_view url) {
    auto result = fatoora::capi::fatoora_ZatcaClientBuilder_set_proxy(this->AsFFI(),
        {url.data(), url.size()});
    return result.is_ok ? diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::monostate>()) : diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> fatoora::ZatcaClientBuilder::disable_proxy() {
    auto result = fatoora::capi::fatoora_ZatcaClientBuilder_disable_proxy(this->AsFFI());
    return result.is_ok ? diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::monostate>()) : diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> fatoora::ZatcaClientBuilder::disable_sandbox_clearance() {
    auto result = fatoora::capi::fatoora_ZatcaClientBuilder_disable_sandbox_clearance(this->AsFFI());
    return result.is_ok ? diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::monostate>()) : diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline diplomat::result<std::unique_ptr<fatoora::ZatcaClient>, std::unique_ptr<fatoora::BindingError>> fatoora::ZatcaClientBuilder::build() const {
    auto result = fatoora::capi::fatoora_ZatcaClientBuilder_build(this->AsFFI());
    return result.is_ok ? diplomat::result<std::unique_ptr<fatoora::ZatcaClient>, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::unique_ptr<fatoora::ZatcaClient>>(std::unique_ptr<fatoora::ZatcaClient>(fatoora::ZatcaClient::FromFFI(result.ok)))) : diplomat::result<std::unique_ptr<fatoora::ZatcaClient>, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline const fatoora::capi::ZatcaClientBuilder* fatoora::ZatcaClientBuilder::AsFFI() const {
    return reinterpret_cast<const fatoora::capi::ZatcaClientBuilder*>(this);
}

inline fatoora::capi::ZatcaClientBuilder* fatoora::ZatcaClientBuilder::AsFFI() {
    return reinterpret_cast<fatoora::capi::ZatcaClientBuilder*>(this);
}

inline const fatoora::ZatcaClientBuilder* fatoora::ZatcaClientBuilder::FromFFI(const fatoora::capi::ZatcaClientBuilder* ptr) {
    return reinterpret_cast<const fatoora::ZatcaClientBuilder*>(ptr);
}

inline fatoora::ZatcaClientBuilder* fatoora::ZatcaClientBuilder::FromFFI(fatoora::capi::ZatcaClientBuilder* ptr) {
    return reinterpret_cast<fatoora::ZatcaClientBuilder*>(ptr);
}

inline void fatoora::ZatcaClientBuilder::operator delete(void* ptr) {
    fatoora::capi::fatoora_ZatcaClientBuilder_destroy(reinterpret_cast<fatoora::capi::ZatcaClientBuilder*>(ptr));
}


#endif // fatoora_ZatcaClientBuilder_HPP
