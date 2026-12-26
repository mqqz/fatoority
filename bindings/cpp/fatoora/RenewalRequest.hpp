#ifndef fatoora_RenewalRequest_HPP
#define fatoora_RenewalRequest_HPP

#include "RenewalRequest.d.hpp"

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
#include "Environment.hpp"
#include "HttpResponse.hpp"
#include "RenewalOutcome.hpp"


namespace fatoora {
namespace capi {
    extern "C" {

    typedef struct fatoora_RenewalRequest_method_result {union { fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_RenewalRequest_method_result;
    fatoora_RenewalRequest_method_result fatoora_RenewalRequest_method(const fatoora::capi::RenewalRequest* self, diplomat::capi::DiplomatWrite* write);

    typedef struct fatoora_RenewalRequest_url_result {union { fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_RenewalRequest_url_result;
    fatoora_RenewalRequest_url_result fatoora_RenewalRequest_url(const fatoora::capi::RenewalRequest* self, diplomat::capi::DiplomatWrite* write);

    typedef struct fatoora_RenewalRequest_headers_json_result {union { fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_RenewalRequest_headers_json_result;
    fatoora_RenewalRequest_headers_json_result fatoora_RenewalRequest_headers_json(const fatoora::capi::RenewalRequest* self, diplomat::capi::DiplomatWrite* write);

    typedef struct fatoora_RenewalRequest_body_result {union {fatoora::capi::Bytes* ok; fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_RenewalRequest_body_result;
    fatoora_RenewalRequest_body_result fatoora_RenewalRequest_body(const fatoora::capi::RenewalRequest* self);

    typedef struct fatoora_RenewalRequest_env_result {union {fatoora::capi::Environment ok; fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_RenewalRequest_env_result;
    fatoora_RenewalRequest_env_result fatoora_RenewalRequest_env(const fatoora::capi::RenewalRequest* self);

    typedef struct fatoora_RenewalRequest_decode_result {union {fatoora::capi::RenewalOutcome* ok; fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_RenewalRequest_decode_result;
    fatoora_RenewalRequest_decode_result fatoora_RenewalRequest_decode(const fatoora::capi::RenewalRequest* self, uint16_t status, diplomat::capi::DiplomatU8View body);

    typedef struct fatoora_RenewalRequest_decode_response_result {union {fatoora::capi::RenewalOutcome* ok; fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_RenewalRequest_decode_response_result;
    fatoora_RenewalRequest_decode_response_result fatoora_RenewalRequest_decode_response(const fatoora::capi::RenewalRequest* self, const fatoora::capi::HttpResponse* response);

    void fatoora_RenewalRequest_destroy(RenewalRequest* self);

    } // extern "C"
} // namespace capi
} // namespace

inline diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>> fatoora::RenewalRequest::method() const {
    std::string output;
    diplomat::capi::DiplomatWrite write = diplomat::WriteFromString(output);
    auto result = fatoora::capi::fatoora_RenewalRequest_method(this->AsFFI(),
        &write);
    return result.is_ok ? diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::string>(std::move(output))) : diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}
template<typename W>
inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> fatoora::RenewalRequest::method_write(W& writeable) const {
    diplomat::capi::DiplomatWrite write = diplomat::WriteTrait<W>::Construct(writeable);
    auto result = fatoora::capi::fatoora_RenewalRequest_method(this->AsFFI(),
        &write);
    return result.is_ok ? diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::monostate>()) : diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>> fatoora::RenewalRequest::url() const {
    std::string output;
    diplomat::capi::DiplomatWrite write = diplomat::WriteFromString(output);
    auto result = fatoora::capi::fatoora_RenewalRequest_url(this->AsFFI(),
        &write);
    return result.is_ok ? diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::string>(std::move(output))) : diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}
template<typename W>
inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> fatoora::RenewalRequest::url_write(W& writeable) const {
    diplomat::capi::DiplomatWrite write = diplomat::WriteTrait<W>::Construct(writeable);
    auto result = fatoora::capi::fatoora_RenewalRequest_url(this->AsFFI(),
        &write);
    return result.is_ok ? diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::monostate>()) : diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>> fatoora::RenewalRequest::headers_json() const {
    std::string output;
    diplomat::capi::DiplomatWrite write = diplomat::WriteFromString(output);
    auto result = fatoora::capi::fatoora_RenewalRequest_headers_json(this->AsFFI(),
        &write);
    return result.is_ok ? diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::string>(std::move(output))) : diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}
template<typename W>
inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> fatoora::RenewalRequest::headers_json_write(W& writeable) const {
    diplomat::capi::DiplomatWrite write = diplomat::WriteTrait<W>::Construct(writeable);
    auto result = fatoora::capi::fatoora_RenewalRequest_headers_json(this->AsFFI(),
        &write);
    return result.is_ok ? diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::monostate>()) : diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline diplomat::result<std::unique_ptr<fatoora::Bytes>, std::unique_ptr<fatoora::BindingError>> fatoora::RenewalRequest::body() const {
    auto result = fatoora::capi::fatoora_RenewalRequest_body(this->AsFFI());
    return result.is_ok ? diplomat::result<std::unique_ptr<fatoora::Bytes>, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::unique_ptr<fatoora::Bytes>>(std::unique_ptr<fatoora::Bytes>(fatoora::Bytes::FromFFI(result.ok)))) : diplomat::result<std::unique_ptr<fatoora::Bytes>, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline diplomat::result<fatoora::Environment, std::unique_ptr<fatoora::BindingError>> fatoora::RenewalRequest::env() const {
    auto result = fatoora::capi::fatoora_RenewalRequest_env(this->AsFFI());
    return result.is_ok ? diplomat::result<fatoora::Environment, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<fatoora::Environment>(fatoora::Environment::FromFFI(result.ok))) : diplomat::result<fatoora::Environment, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline diplomat::result<std::unique_ptr<fatoora::RenewalOutcome>, std::unique_ptr<fatoora::BindingError>> fatoora::RenewalRequest::decode(uint16_t status, diplomat::span<const uint8_t> body) const {
    auto result = fatoora::capi::fatoora_RenewalRequest_decode(this->AsFFI(),
        status,
        {body.data(), body.size()});
    return result.is_ok ? diplomat::result<std::unique_ptr<fatoora::RenewalOutcome>, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::unique_ptr<fatoora::RenewalOutcome>>(std::unique_ptr<fatoora::RenewalOutcome>(fatoora::RenewalOutcome::FromFFI(result.ok)))) : diplomat::result<std::unique_ptr<fatoora::RenewalOutcome>, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline diplomat::result<std::unique_ptr<fatoora::RenewalOutcome>, std::unique_ptr<fatoora::BindingError>> fatoora::RenewalRequest::decode_response(const fatoora::HttpResponse& response) const {
    auto result = fatoora::capi::fatoora_RenewalRequest_decode_response(this->AsFFI(),
        response.AsFFI());
    return result.is_ok ? diplomat::result<std::unique_ptr<fatoora::RenewalOutcome>, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::unique_ptr<fatoora::RenewalOutcome>>(std::unique_ptr<fatoora::RenewalOutcome>(fatoora::RenewalOutcome::FromFFI(result.ok)))) : diplomat::result<std::unique_ptr<fatoora::RenewalOutcome>, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline const fatoora::capi::RenewalRequest* fatoora::RenewalRequest::AsFFI() const {
    return reinterpret_cast<const fatoora::capi::RenewalRequest*>(this);
}

inline fatoora::capi::RenewalRequest* fatoora::RenewalRequest::AsFFI() {
    return reinterpret_cast<fatoora::capi::RenewalRequest*>(this);
}

inline const fatoora::RenewalRequest* fatoora::RenewalRequest::FromFFI(const fatoora::capi::RenewalRequest* ptr) {
    return reinterpret_cast<const fatoora::RenewalRequest*>(ptr);
}

inline fatoora::RenewalRequest* fatoora::RenewalRequest::FromFFI(fatoora::capi::RenewalRequest* ptr) {
    return reinterpret_cast<fatoora::RenewalRequest*>(ptr);
}

inline void fatoora::RenewalRequest::operator delete(void* ptr) {
    fatoora::capi::fatoora_RenewalRequest_destroy(reinterpret_cast<fatoora::capi::RenewalRequest*>(ptr));
}


#endif // fatoora_RenewalRequest_HPP
