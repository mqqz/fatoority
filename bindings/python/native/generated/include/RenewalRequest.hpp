#ifndef _NATIVE_RenewalRequest_HPP
#define _NATIVE_RenewalRequest_HPP

#include "RenewalRequest.d.hpp"

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include <memory>
#include <functional>
#include <optional>
#include <cstdlib>
#include "BindingError.hpp"
#include "Bytes.hpp"
#include "Environment.hpp"
#include "HttpResponse.hpp"
#include "RenewalOutcome.hpp"
#include "diplomat_runtime.hpp"


namespace _native {
namespace capi {
    extern "C" {

    typedef struct fatoora_RenewalRequest_method_result {union { _native::capi::BindingError* err;}; bool is_ok;} fatoora_RenewalRequest_method_result;
    fatoora_RenewalRequest_method_result fatoora_RenewalRequest_method(const _native::capi::RenewalRequest* self, _native::diplomat::capi::DiplomatWrite* write);

    typedef struct fatoora_RenewalRequest_url_result {union { _native::capi::BindingError* err;}; bool is_ok;} fatoora_RenewalRequest_url_result;
    fatoora_RenewalRequest_url_result fatoora_RenewalRequest_url(const _native::capi::RenewalRequest* self, _native::diplomat::capi::DiplomatWrite* write);

    typedef struct fatoora_RenewalRequest_endpoint_result {union { _native::capi::BindingError* err;}; bool is_ok;} fatoora_RenewalRequest_endpoint_result;
    fatoora_RenewalRequest_endpoint_result fatoora_RenewalRequest_endpoint(const _native::capi::RenewalRequest* self, _native::diplomat::capi::DiplomatWrite* write);

    typedef struct fatoora_RenewalRequest_headers_json_result {union { _native::capi::BindingError* err;}; bool is_ok;} fatoora_RenewalRequest_headers_json_result;
    fatoora_RenewalRequest_headers_json_result fatoora_RenewalRequest_headers_json(const _native::capi::RenewalRequest* self, _native::diplomat::capi::DiplomatWrite* write);

    typedef struct fatoora_RenewalRequest_body_result {union {_native::capi::Bytes* ok; _native::capi::BindingError* err;}; bool is_ok;} fatoora_RenewalRequest_body_result;
    fatoora_RenewalRequest_body_result fatoora_RenewalRequest_body(const _native::capi::RenewalRequest* self);

    typedef struct fatoora_RenewalRequest_env_result {union {_native::capi::Environment ok; _native::capi::BindingError* err;}; bool is_ok;} fatoora_RenewalRequest_env_result;
    fatoora_RenewalRequest_env_result fatoora_RenewalRequest_env(const _native::capi::RenewalRequest* self);

    typedef struct fatoora_RenewalRequest_decode_result {union {_native::capi::RenewalOutcome* ok; _native::capi::BindingError* err;}; bool is_ok;} fatoora_RenewalRequest_decode_result;
    fatoora_RenewalRequest_decode_result fatoora_RenewalRequest_decode(const _native::capi::RenewalRequest* self, uint16_t status, _native::diplomat::capi::DiplomatU8View body);

    typedef struct fatoora_RenewalRequest_decode_response_result {union {_native::capi::RenewalOutcome* ok; _native::capi::BindingError* err;}; bool is_ok;} fatoora_RenewalRequest_decode_response_result;
    fatoora_RenewalRequest_decode_response_result fatoora_RenewalRequest_decode_response(const _native::capi::RenewalRequest* self, const _native::capi::HttpResponse* response);

    void fatoora_RenewalRequest_destroy(RenewalRequest* self);

    } // extern "C"
} // namespace capi
} // namespace

inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> _native::RenewalRequest::method() const {
    std::string output;
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteFromString(output);
    auto result = _native::capi::fatoora_RenewalRequest_method(this->AsFFI(),
        &write);
    return result.is_ok ? _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::string>(std::move(output))) : _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}
template<typename W>
inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> _native::RenewalRequest::method_write(W& writeable) const {
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = _native::capi::fatoora_RenewalRequest_method(this->AsFFI(),
        &write);
    return result.is_ok ? _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::monostate>()) : _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> _native::RenewalRequest::url() const {
    std::string output;
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteFromString(output);
    auto result = _native::capi::fatoora_RenewalRequest_url(this->AsFFI(),
        &write);
    return result.is_ok ? _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::string>(std::move(output))) : _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}
template<typename W>
inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> _native::RenewalRequest::url_write(W& writeable) const {
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = _native::capi::fatoora_RenewalRequest_url(this->AsFFI(),
        &write);
    return result.is_ok ? _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::monostate>()) : _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> _native::RenewalRequest::endpoint() const {
    std::string output;
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteFromString(output);
    auto result = _native::capi::fatoora_RenewalRequest_endpoint(this->AsFFI(),
        &write);
    return result.is_ok ? _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::string>(std::move(output))) : _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}
template<typename W>
inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> _native::RenewalRequest::endpoint_write(W& writeable) const {
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = _native::capi::fatoora_RenewalRequest_endpoint(this->AsFFI(),
        &write);
    return result.is_ok ? _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::monostate>()) : _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> _native::RenewalRequest::headers_json() const {
    std::string output;
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteFromString(output);
    auto result = _native::capi::fatoora_RenewalRequest_headers_json(this->AsFFI(),
        &write);
    return result.is_ok ? _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::string>(std::move(output))) : _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}
template<typename W>
inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> _native::RenewalRequest::headers_json_write(W& writeable) const {
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = _native::capi::fatoora_RenewalRequest_headers_json(this->AsFFI(),
        &write);
    return result.is_ok ? _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::monostate>()) : _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<std::unique_ptr<_native::Bytes>, std::unique_ptr<_native::BindingError>> _native::RenewalRequest::body() const {
    auto result = _native::capi::fatoora_RenewalRequest_body(this->AsFFI());
    return result.is_ok ? _native::diplomat::result<std::unique_ptr<_native::Bytes>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::unique_ptr<_native::Bytes>>(std::unique_ptr<_native::Bytes>(_native::Bytes::FromFFI(result.ok)))) : _native::diplomat::result<std::unique_ptr<_native::Bytes>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<_native::Environment, std::unique_ptr<_native::BindingError>> _native::RenewalRequest::env() const {
    auto result = _native::capi::fatoora_RenewalRequest_env(this->AsFFI());
    return result.is_ok ? _native::diplomat::result<_native::Environment, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<_native::Environment>(_native::Environment::FromFFI(result.ok))) : _native::diplomat::result<_native::Environment, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<std::unique_ptr<_native::RenewalOutcome>, std::unique_ptr<_native::BindingError>> _native::RenewalRequest::decode(uint16_t status, _native::diplomat::span<const uint8_t> body) const {
    auto result = _native::capi::fatoora_RenewalRequest_decode(this->AsFFI(),
        status,
        {body.data(), body.size()});
    return result.is_ok ? _native::diplomat::result<std::unique_ptr<_native::RenewalOutcome>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::unique_ptr<_native::RenewalOutcome>>(std::unique_ptr<_native::RenewalOutcome>(_native::RenewalOutcome::FromFFI(result.ok)))) : _native::diplomat::result<std::unique_ptr<_native::RenewalOutcome>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<std::unique_ptr<_native::RenewalOutcome>, std::unique_ptr<_native::BindingError>> _native::RenewalRequest::decode_response(const _native::HttpResponse& response) const {
    auto result = _native::capi::fatoora_RenewalRequest_decode_response(this->AsFFI(),
        response.AsFFI());
    return result.is_ok ? _native::diplomat::result<std::unique_ptr<_native::RenewalOutcome>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::unique_ptr<_native::RenewalOutcome>>(std::unique_ptr<_native::RenewalOutcome>(_native::RenewalOutcome::FromFFI(result.ok)))) : _native::diplomat::result<std::unique_ptr<_native::RenewalOutcome>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline const _native::capi::RenewalRequest* _native::RenewalRequest::AsFFI() const {
    return reinterpret_cast<const _native::capi::RenewalRequest*>(this);
}

inline _native::capi::RenewalRequest* _native::RenewalRequest::AsFFI() {
    return reinterpret_cast<_native::capi::RenewalRequest*>(this);
}

inline const _native::RenewalRequest* _native::RenewalRequest::FromFFI(const _native::capi::RenewalRequest* ptr) {
    return reinterpret_cast<const _native::RenewalRequest*>(ptr);
}

inline _native::RenewalRequest* _native::RenewalRequest::FromFFI(_native::capi::RenewalRequest* ptr) {
    return reinterpret_cast<_native::RenewalRequest*>(ptr);
}

inline void _native::RenewalRequest::operator delete(void* ptr) {
    _native::capi::fatoora_RenewalRequest_destroy(reinterpret_cast<_native::capi::RenewalRequest*>(ptr));
}


#endif // _NATIVE_RenewalRequest_HPP
