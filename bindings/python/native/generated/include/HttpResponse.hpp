#ifndef _NATIVE_HttpResponse_HPP
#define _NATIVE_HttpResponse_HPP

#include "HttpResponse.d.hpp"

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
#include "diplomat_runtime.hpp"


namespace _native {
namespace capi {
    extern "C" {

    typedef struct fatoora_HttpResponse_received_result {union {_native::capi::HttpResponse* ok; _native::capi::BindingError* err;}; bool is_ok;} fatoora_HttpResponse_received_result;
    fatoora_HttpResponse_received_result fatoora_HttpResponse_received(uint16_t status, _native::diplomat::capi::DiplomatStringView headers_json, _native::diplomat::capi::DiplomatU8View body);

    typedef struct fatoora_HttpResponse_interrupted_result {union {_native::capi::HttpResponse* ok; _native::capi::BindingError* err;}; bool is_ok;} fatoora_HttpResponse_interrupted_result;
    fatoora_HttpResponse_interrupted_result fatoora_HttpResponse_interrupted(uint16_t status, _native::diplomat::capi::DiplomatStringView headers_json, _native::diplomat::capi::DiplomatU8View body, _native::diplomat::capi::DiplomatStringView message);

    typedef struct fatoora_HttpResponse_too_large_result {union {_native::capi::HttpResponse* ok; _native::capi::BindingError* err;}; bool is_ok;} fatoora_HttpResponse_too_large_result;
    fatoora_HttpResponse_too_large_result fatoora_HttpResponse_too_large(uint16_t status, _native::diplomat::capi::DiplomatStringView headers_json, _native::diplomat::capi::DiplomatU8View body, uint32_t limit);

    uint16_t fatoora_HttpResponse_status(const _native::capi::HttpResponse* self);

    typedef struct fatoora_HttpResponse_headers_json_result {union { _native::capi::BindingError* err;}; bool is_ok;} fatoora_HttpResponse_headers_json_result;
    fatoora_HttpResponse_headers_json_result fatoora_HttpResponse_headers_json(const _native::capi::HttpResponse* self, _native::diplomat::capi::DiplomatWrite* write);

    typedef struct fatoora_HttpResponse_header_result { bool is_ok;} fatoora_HttpResponse_header_result;
    fatoora_HttpResponse_header_result fatoora_HttpResponse_header(const _native::capi::HttpResponse* self, _native::diplomat::capi::DiplomatStringView name, _native::diplomat::capi::DiplomatWrite* write);

    typedef struct fatoora_HttpResponse_body_result {union {_native::capi::Bytes* ok; _native::capi::BindingError* err;}; bool is_ok;} fatoora_HttpResponse_body_result;
    fatoora_HttpResponse_body_result fatoora_HttpResponse_body(const _native::capi::HttpResponse* self);

    bool fatoora_HttpResponse_is_complete(const _native::capi::HttpResponse* self);

    typedef struct fatoora_HttpResponse_exceeded_limit_result {union {uint32_t ok; }; bool is_ok;} fatoora_HttpResponse_exceeded_limit_result;
    fatoora_HttpResponse_exceeded_limit_result fatoora_HttpResponse_exceeded_limit(const _native::capi::HttpResponse* self);

    typedef struct fatoora_HttpResponse_retry_after_seconds_result {union {uint32_t ok; }; bool is_ok;} fatoora_HttpResponse_retry_after_seconds_result;
    fatoora_HttpResponse_retry_after_seconds_result fatoora_HttpResponse_retry_after_seconds(const _native::capi::HttpResponse* self);

    void fatoora_HttpResponse_destroy(HttpResponse* self);

    } // extern "C"
} // namespace capi
} // namespace

inline _native::diplomat::result<std::unique_ptr<_native::HttpResponse>, std::unique_ptr<_native::BindingError>> _native::HttpResponse::received(uint16_t status, std::string_view headers_json, _native::diplomat::span<const uint8_t> body) {
    auto result = _native::capi::fatoora_HttpResponse_received(status,
        {headers_json.data(), headers_json.size()},
        {body.data(), body.size()});
    return result.is_ok ? _native::diplomat::result<std::unique_ptr<_native::HttpResponse>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::unique_ptr<_native::HttpResponse>>(std::unique_ptr<_native::HttpResponse>(_native::HttpResponse::FromFFI(result.ok)))) : _native::diplomat::result<std::unique_ptr<_native::HttpResponse>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<std::unique_ptr<_native::HttpResponse>, std::unique_ptr<_native::BindingError>> _native::HttpResponse::interrupted(uint16_t status, std::string_view headers_json, _native::diplomat::span<const uint8_t> body, std::string_view message) {
    auto result = _native::capi::fatoora_HttpResponse_interrupted(status,
        {headers_json.data(), headers_json.size()},
        {body.data(), body.size()},
        {message.data(), message.size()});
    return result.is_ok ? _native::diplomat::result<std::unique_ptr<_native::HttpResponse>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::unique_ptr<_native::HttpResponse>>(std::unique_ptr<_native::HttpResponse>(_native::HttpResponse::FromFFI(result.ok)))) : _native::diplomat::result<std::unique_ptr<_native::HttpResponse>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline _native::diplomat::result<std::unique_ptr<_native::HttpResponse>, std::unique_ptr<_native::BindingError>> _native::HttpResponse::too_large(uint16_t status, std::string_view headers_json, _native::diplomat::span<const uint8_t> body, uint32_t limit) {
    auto result = _native::capi::fatoora_HttpResponse_too_large(status,
        {headers_json.data(), headers_json.size()},
        {body.data(), body.size()},
        limit);
    return result.is_ok ? _native::diplomat::result<std::unique_ptr<_native::HttpResponse>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::unique_ptr<_native::HttpResponse>>(std::unique_ptr<_native::HttpResponse>(_native::HttpResponse::FromFFI(result.ok)))) : _native::diplomat::result<std::unique_ptr<_native::HttpResponse>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline uint16_t _native::HttpResponse::status() const {
    auto result = _native::capi::fatoora_HttpResponse_status(this->AsFFI());
    return result;
}

inline _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>> _native::HttpResponse::headers_json() const {
    std::string output;
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteFromString(output);
    auto result = _native::capi::fatoora_HttpResponse_headers_json(this->AsFFI(),
        &write);
    return result.is_ok ? _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::string>(std::move(output))) : _native::diplomat::result<std::string, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}
template<typename W>
inline _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>> _native::HttpResponse::headers_json_write(W& writeable) const {
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = _native::capi::fatoora_HttpResponse_headers_json(this->AsFFI(),
        &write);
    return result.is_ok ? _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::monostate>()) : _native::diplomat::result<std::monostate, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline std::optional<std::string> _native::HttpResponse::header(std::string_view name) const {
    std::string output;
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteFromString(output);
    auto result = _native::capi::fatoora_HttpResponse_header(this->AsFFI(),
        {name.data(), name.size()},
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> _native::HttpResponse::header_write(std::string_view name, W& writeable) const {
    _native::diplomat::capi::DiplomatWrite write = _native::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = _native::capi::fatoora_HttpResponse_header(this->AsFFI(),
        {name.data(), name.size()},
        &write);
    return result.is_ok ? std::optional<std::monostate>(std::monostate()) : std::nullopt;
}

inline _native::diplomat::result<std::unique_ptr<_native::Bytes>, std::unique_ptr<_native::BindingError>> _native::HttpResponse::body() const {
    auto result = _native::capi::fatoora_HttpResponse_body(this->AsFFI());
    return result.is_ok ? _native::diplomat::result<std::unique_ptr<_native::Bytes>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Ok<std::unique_ptr<_native::Bytes>>(std::unique_ptr<_native::Bytes>(_native::Bytes::FromFFI(result.ok)))) : _native::diplomat::result<std::unique_ptr<_native::Bytes>, std::unique_ptr<_native::BindingError>>(_native::diplomat::Err<std::unique_ptr<_native::BindingError>>(std::unique_ptr<_native::BindingError>(_native::BindingError::FromFFI(result.err))));
}

inline bool _native::HttpResponse::is_complete() const {
    auto result = _native::capi::fatoora_HttpResponse_is_complete(this->AsFFI());
    return result;
}

inline std::optional<uint32_t> _native::HttpResponse::exceeded_limit() const {
    auto result = _native::capi::fatoora_HttpResponse_exceeded_limit(this->AsFFI());
    return result.is_ok ? std::optional<uint32_t>(result.ok) : std::nullopt;
}

inline std::optional<uint32_t> _native::HttpResponse::retry_after_seconds() const {
    auto result = _native::capi::fatoora_HttpResponse_retry_after_seconds(this->AsFFI());
    return result.is_ok ? std::optional<uint32_t>(result.ok) : std::nullopt;
}

inline const _native::capi::HttpResponse* _native::HttpResponse::AsFFI() const {
    return reinterpret_cast<const _native::capi::HttpResponse*>(this);
}

inline _native::capi::HttpResponse* _native::HttpResponse::AsFFI() {
    return reinterpret_cast<_native::capi::HttpResponse*>(this);
}

inline const _native::HttpResponse* _native::HttpResponse::FromFFI(const _native::capi::HttpResponse* ptr) {
    return reinterpret_cast<const _native::HttpResponse*>(ptr);
}

inline _native::HttpResponse* _native::HttpResponse::FromFFI(_native::capi::HttpResponse* ptr) {
    return reinterpret_cast<_native::HttpResponse*>(ptr);
}

inline void _native::HttpResponse::operator delete(void* ptr) {
    _native::capi::fatoora_HttpResponse_destroy(reinterpret_cast<_native::capi::HttpResponse*>(ptr));
}


#endif // _NATIVE_HttpResponse_HPP
