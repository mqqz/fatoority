#ifndef _NATIVE_ZatcaClientBuilder_HPP
#define _NATIVE_ZatcaClientBuilder_HPP

#include "ZatcaClientBuilder.d.hpp"

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include <memory>
#include <functional>
#include <optional>
#include <cstdlib>
#include "BindingError.hpp"
#include "Config.hpp"
#include "ZatcaClient.hpp"
#include "diplomat_runtime.hpp"


namespace _native {
namespace capi {
    extern "C" {

    _native::capi::ZatcaClientBuilder* fatoora_ZatcaClientBuilder_new(const _native::capi::Config* config);

    typedef struct fatoora_ZatcaClientBuilder_set_timeout_result {union { _native::capi::BindingError* err;}; bool is_ok;} fatoora_ZatcaClientBuilder_set_timeout_result;
    fatoora_ZatcaClientBuilder_set_timeout_result fatoora_ZatcaClientBuilder_set_timeout(_native::capi::ZatcaClientBuilder* self, uint32_t timeout_ms);

    typedef struct fatoora_ZatcaClientBuilder_set_connect_timeout_result {union { _native::capi::BindingError* err;}; bool is_ok;} fatoora_ZatcaClientBuilder_set_connect_timeout_result;
    fatoora_ZatcaClientBuilder_set_connect_timeout_result fatoora_ZatcaClientBuilder_set_connect_timeout(_native::capi::ZatcaClientBuilder* self, uint32_t timeout_ms);

    typedef struct fatoora_ZatcaClientBuilder_set_max_response_bytes_result {union { _native::capi::BindingError* err;}; bool is_ok;} fatoora_ZatcaClientBuilder_set_max_response_bytes_result;
    fatoora_ZatcaClientBuilder_set_max_response_bytes_result fatoora_ZatcaClientBuilder_set_max_response_bytes(_native::capi::ZatcaClientBuilder* self, uint32_t bytes);

    typedef struct fatoora_ZatcaClientBuilder_set_endpoint_result {union { _native::capi::BindingError* err;}; bool is_ok;} fatoora_ZatcaClientBuilder_set_endpoint_result;
    fatoora_ZatcaClientBuilder_set_endpoint_result fatoora_ZatcaClientBuilder_set_endpoint(_native::capi::ZatcaClientBuilder* self, _native::diplomat::capi::DiplomatStringView url);

    typedef struct fatoora_ZatcaClientBuilder_set_proxy_result {union { _native::capi::BindingError* err;}; bool is_ok;} fatoora_ZatcaClientBuilder_set_proxy_result;
    fatoora_ZatcaClientBuilder_set_proxy_result fatoora_ZatcaClientBuilder_set_proxy(_native::capi::ZatcaClientBuilder* self, _native::diplomat::capi::DiplomatStringView url);

    typedef struct fatoora_ZatcaClientBuilder_disable_proxy_result {union { _native::capi::BindingError* err;}; bool is_ok;} fatoora_ZatcaClientBuilder_disable_proxy_result;
    fatoora_ZatcaClientBuilder_disable_proxy_result fatoora_ZatcaClientBuilder_disable_proxy(_native::capi::ZatcaClientBuilder* self);

    typedef struct fatoora_ZatcaClientBuilder_disable_sandbox_clearance_result {union { _native::capi::BindingError* err;}; bool is_ok;} fatoora_ZatcaClientBuilder_disable_sandbox_clearance_result;
    fatoora_ZatcaClientBuilder_disable_sandbox_clearance_result fatoora_ZatcaClientBuilder_disable_sandbox_clearance(_native::capi::ZatcaClientBuilder* self);

    typedef struct fatoora_ZatcaClientBuilder_build_result {union {_native::capi::ZatcaClient* ok; _native::capi::BindingError* err;}; bool is_ok;} fatoora_ZatcaClientBuilder_build_result;
    fatoora_ZatcaClientBuilder_build_result fatoora_ZatcaClientBuilder_build(const _native::capi::ZatcaClientBuilder* self);

    void fatoora_ZatcaClientBuilder_destroy(ZatcaClientBuilder* self);

    } // extern "C"
} // namespace capi
} // namespace

inline std::unique_ptr<_native::ZatcaClientBuilder> _native::ZatcaClientBuilder::new_(const _native::Config& config) {
    auto result = _native::capi::fatoora_ZatcaClientBuilder_new(config.AsFFI());
    return std::unique_ptr<_native::ZatcaClientBuilder>(_native::ZatcaClientBuilder::FromFFI(result));
}

inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> _native::ZatcaClientBuilder::set_timeout(uint32_t timeout_ms) {
    auto result = _native::capi::fatoora_ZatcaClientBuilder_set_timeout(this->AsFFI(),
        timeout_ms);
    return result.is_ok ? _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::monostate>()) : _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> _native::ZatcaClientBuilder::set_connect_timeout(uint32_t timeout_ms) {
    auto result = _native::capi::fatoora_ZatcaClientBuilder_set_connect_timeout(this->AsFFI(),
        timeout_ms);
    return result.is_ok ? _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::monostate>()) : _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> _native::ZatcaClientBuilder::set_max_response_bytes(uint32_t bytes) {
    auto result = _native::capi::fatoora_ZatcaClientBuilder_set_max_response_bytes(this->AsFFI(),
        bytes);
    return result.is_ok ? _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::monostate>()) : _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> _native::ZatcaClientBuilder::set_endpoint(std::string_view url) {
    auto result = _native::capi::fatoora_ZatcaClientBuilder_set_endpoint(this->AsFFI(),
        {url.data(), url.size()});
    return result.is_ok ? _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::monostate>()) : _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> _native::ZatcaClientBuilder::set_proxy(std::string_view url) {
    auto result = _native::capi::fatoora_ZatcaClientBuilder_set_proxy(this->AsFFI(),
        {url.data(), url.size()});
    return result.is_ok ? _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::monostate>()) : _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> _native::ZatcaClientBuilder::disable_proxy() {
    auto result = _native::capi::fatoora_ZatcaClientBuilder_disable_proxy(this->AsFFI());
    return result.is_ok ? _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::monostate>()) : _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> _native::ZatcaClientBuilder::disable_sandbox_clearance() {
    auto result = _native::capi::fatoora_ZatcaClientBuilder_disable_sandbox_clearance(this->AsFFI());
    return result.is_ok ? _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::monostate>()) : _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<std::unique_ptr<_native::ZatcaClient>, std::unique_ptr<_native::BindingError>> _native::ZatcaClientBuilder::build() const {
    auto result = _native::capi::fatoora_ZatcaClientBuilder_build(this->AsFFI());
    return result.is_ok ? _native::diplomat::result<std::unique_ptr<_native::ZatcaClient>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::unique_ptr<_native::ZatcaClient>>(std::unique_ptr<_native::ZatcaClient>(_native::ZatcaClient::FromFFI(result.ok)))) : _native::diplomat::result<std::unique_ptr<_native::ZatcaClient>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline const _native::capi::ZatcaClientBuilder* _native::ZatcaClientBuilder::AsFFI() const {
    return reinterpret_cast<const _native::capi::ZatcaClientBuilder*>(this);
}

inline _native::capi::ZatcaClientBuilder* _native::ZatcaClientBuilder::AsFFI() {
    return reinterpret_cast<_native::capi::ZatcaClientBuilder*>(this);
}

inline const _native::ZatcaClientBuilder* _native::ZatcaClientBuilder::FromFFI(const _native::capi::ZatcaClientBuilder* ptr) {
    return reinterpret_cast<const _native::ZatcaClientBuilder*>(ptr);
}

inline _native::ZatcaClientBuilder* _native::ZatcaClientBuilder::FromFFI(_native::capi::ZatcaClientBuilder* ptr) {
    return reinterpret_cast<_native::ZatcaClientBuilder*>(ptr);
}

inline void _native::ZatcaClientBuilder::operator delete(void* ptr) {
    _native::capi::fatoora_ZatcaClientBuilder_destroy(reinterpret_cast<_native::capi::ZatcaClientBuilder*>(ptr));
}


#endif // _NATIVE_ZatcaClientBuilder_HPP
