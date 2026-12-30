#ifndef fatoora_HttpResponse_HPP
#define fatoora_HttpResponse_HPP

#include "HttpResponse.d.hpp"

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
#include "Bytes.hpp"


namespace fatoora {
namespace capi {
    extern "C" {

    typedef struct fatoora_HttpResponse_new_result {union {fatoora::capi::HttpResponse* ok; fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_HttpResponse_new_result;
    fatoora_HttpResponse_new_result fatoora_HttpResponse_new(uint16_t status, diplomat::capi::DiplomatU8View body);

    typedef struct fatoora_HttpResponse_add_header_result {union { fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_HttpResponse_add_header_result;
    fatoora_HttpResponse_add_header_result fatoora_HttpResponse_add_header(fatoora::capi::HttpResponse* self, diplomat::capi::DiplomatStringView name, diplomat::capi::DiplomatStringView value);

    typedef struct fatoora_HttpResponse_mark_incomplete_result {union { fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_HttpResponse_mark_incomplete_result;
    fatoora_HttpResponse_mark_incomplete_result fatoora_HttpResponse_mark_incomplete(fatoora::capi::HttpResponse* self);

    typedef struct fatoora_HttpResponse_mark_too_large_result {union { fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_HttpResponse_mark_too_large_result;
    fatoora_HttpResponse_mark_too_large_result fatoora_HttpResponse_mark_too_large(fatoora::capi::HttpResponse* self, uint32_t limit);

    uint16_t fatoora_HttpResponse_status(const fatoora::capi::HttpResponse* self);

    typedef struct fatoora_HttpResponse_headers_json_result {union { fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_HttpResponse_headers_json_result;
    fatoora_HttpResponse_headers_json_result fatoora_HttpResponse_headers_json(const fatoora::capi::HttpResponse* self, diplomat::capi::DiplomatWrite* write);

    typedef struct fatoora_HttpResponse_header_result { bool is_ok;} fatoora_HttpResponse_header_result;
    fatoora_HttpResponse_header_result fatoora_HttpResponse_header(const fatoora::capi::HttpResponse* self, diplomat::capi::DiplomatStringView name, diplomat::capi::DiplomatWrite* write);

    typedef struct fatoora_HttpResponse_body_result {union {fatoora::capi::Bytes* ok; fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_HttpResponse_body_result;
    fatoora_HttpResponse_body_result fatoora_HttpResponse_body(const fatoora::capi::HttpResponse* self);

    bool fatoora_HttpResponse_is_complete(const fatoora::capi::HttpResponse* self);

    typedef struct fatoora_HttpResponse_exceeded_limit_result {union {uint32_t ok; }; bool is_ok;} fatoora_HttpResponse_exceeded_limit_result;
    fatoora_HttpResponse_exceeded_limit_result fatoora_HttpResponse_exceeded_limit(const fatoora::capi::HttpResponse* self);

    typedef struct fatoora_HttpResponse_retry_after_seconds_result {union {uint32_t ok; }; bool is_ok;} fatoora_HttpResponse_retry_after_seconds_result;
    fatoora_HttpResponse_retry_after_seconds_result fatoora_HttpResponse_retry_after_seconds(const fatoora::capi::HttpResponse* self);

    void fatoora_HttpResponse_destroy(HttpResponse* self);

    } // extern "C"
} // namespace capi
} // namespace

inline diplomat::result<std::unique_ptr<fatoora::HttpResponse>, std::unique_ptr<fatoora::BindingError>> fatoora::HttpResponse::new_(uint16_t status, diplomat::span<const uint8_t> body) {
    auto result = fatoora::capi::fatoora_HttpResponse_new(status,
        {body.data(), body.size()});
    return result.is_ok ? diplomat::result<std::unique_ptr<fatoora::HttpResponse>, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::unique_ptr<fatoora::HttpResponse>>(std::unique_ptr<fatoora::HttpResponse>(fatoora::HttpResponse::FromFFI(result.ok)))) : diplomat::result<std::unique_ptr<fatoora::HttpResponse>, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> fatoora::HttpResponse::add_header(std::string_view name, std::string_view value) {
    auto result = fatoora::capi::fatoora_HttpResponse_add_header(this->AsFFI(),
        {name.data(), name.size()},
        {value.data(), value.size()});
    return result.is_ok ? diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::monostate>()) : diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> fatoora::HttpResponse::mark_incomplete() {
    auto result = fatoora::capi::fatoora_HttpResponse_mark_incomplete(this->AsFFI());
    return result.is_ok ? diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::monostate>()) : diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> fatoora::HttpResponse::mark_too_large(uint32_t limit) {
    auto result = fatoora::capi::fatoora_HttpResponse_mark_too_large(this->AsFFI(),
        limit);
    return result.is_ok ? diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::monostate>()) : diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline uint16_t fatoora::HttpResponse::status() const {
    auto result = fatoora::capi::fatoora_HttpResponse_status(this->AsFFI());
    return result;
}

inline diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>> fatoora::HttpResponse::headers_json() const {
    std::string output;
    diplomat::capi::DiplomatWrite write = diplomat::WriteFromString(output);
    auto result = fatoora::capi::fatoora_HttpResponse_headers_json(this->AsFFI(),
        &write);
    return result.is_ok ? diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::string>(std::move(output))) : diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}
template<typename W>
inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> fatoora::HttpResponse::headers_json_write(W& writeable) const {
    diplomat::capi::DiplomatWrite write = diplomat::WriteTrait<W>::Construct(writeable);
    auto result = fatoora::capi::fatoora_HttpResponse_headers_json(this->AsFFI(),
        &write);
    return result.is_ok ? diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::monostate>()) : diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline std::optional<std::string> fatoora::HttpResponse::header(std::string_view name) const {
    std::string output;
    diplomat::capi::DiplomatWrite write = diplomat::WriteFromString(output);
    auto result = fatoora::capi::fatoora_HttpResponse_header(this->AsFFI(),
        {name.data(), name.size()},
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> fatoora::HttpResponse::header_write(std::string_view name, W& writeable) const {
    diplomat::capi::DiplomatWrite write = diplomat::WriteTrait<W>::Construct(writeable);
    auto result = fatoora::capi::fatoora_HttpResponse_header(this->AsFFI(),
        {name.data(), name.size()},
        &write);
    return result.is_ok ? std::optional<std::monostate>(std::monostate()) : std::nullopt;
}

inline diplomat::result<std::unique_ptr<fatoora::Bytes>, std::unique_ptr<fatoora::BindingError>> fatoora::HttpResponse::body() const {
    auto result = fatoora::capi::fatoora_HttpResponse_body(this->AsFFI());
    return result.is_ok ? diplomat::result<std::unique_ptr<fatoora::Bytes>, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::unique_ptr<fatoora::Bytes>>(std::unique_ptr<fatoora::Bytes>(fatoora::Bytes::FromFFI(result.ok)))) : diplomat::result<std::unique_ptr<fatoora::Bytes>, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline bool fatoora::HttpResponse::is_complete() const {
    auto result = fatoora::capi::fatoora_HttpResponse_is_complete(this->AsFFI());
    return result;
}

inline std::optional<uint32_t> fatoora::HttpResponse::exceeded_limit() const {
    auto result = fatoora::capi::fatoora_HttpResponse_exceeded_limit(this->AsFFI());
    return result.is_ok ? std::optional<uint32_t>(result.ok) : std::nullopt;
}

inline std::optional<uint32_t> fatoora::HttpResponse::retry_after_seconds() const {
    auto result = fatoora::capi::fatoora_HttpResponse_retry_after_seconds(this->AsFFI());
    return result.is_ok ? std::optional<uint32_t>(result.ok) : std::nullopt;
}

inline const fatoora::capi::HttpResponse* fatoora::HttpResponse::AsFFI() const {
    return reinterpret_cast<const fatoora::capi::HttpResponse*>(this);
}

inline fatoora::capi::HttpResponse* fatoora::HttpResponse::AsFFI() {
    return reinterpret_cast<fatoora::capi::HttpResponse*>(this);
}

inline const fatoora::HttpResponse* fatoora::HttpResponse::FromFFI(const fatoora::capi::HttpResponse* ptr) {
    return reinterpret_cast<const fatoora::HttpResponse*>(ptr);
}

inline fatoora::HttpResponse* fatoora::HttpResponse::FromFFI(fatoora::capi::HttpResponse* ptr) {
    return reinterpret_cast<fatoora::HttpResponse*>(ptr);
}

inline void fatoora::HttpResponse::operator delete(void* ptr) {
    fatoora::capi::fatoora_HttpResponse_destroy(reinterpret_cast<fatoora::capi::HttpResponse*>(ptr));
}


#endif // fatoora_HttpResponse_HPP
