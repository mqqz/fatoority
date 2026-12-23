#ifndef fatoora_PendingXmlSignature_HPP
#define fatoora_PendingXmlSignature_HPP

#include "PendingXmlSignature.d.hpp"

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


namespace fatoora {
namespace capi {
    extern "C" {

    diplomat::capi::DiplomatU8View fatoora_PendingXmlSignature_prehash(const fatoora::capi::PendingXmlSignature* self);

    typedef struct fatoora_PendingXmlSignature_finish_der_result {union { fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_PendingXmlSignature_finish_der_result;
    fatoora_PendingXmlSignature_finish_der_result fatoora_PendingXmlSignature_finish_der(fatoora::capi::PendingXmlSignature* self, diplomat::capi::DiplomatU8View signature, diplomat::capi::DiplomatWrite* write);

    typedef struct fatoora_PendingXmlSignature_finish_raw_result {union { fatoora::capi::BindingError* err;}; bool is_ok;} fatoora_PendingXmlSignature_finish_raw_result;
    fatoora_PendingXmlSignature_finish_raw_result fatoora_PendingXmlSignature_finish_raw(fatoora::capi::PendingXmlSignature* self, diplomat::capi::DiplomatU8View signature, diplomat::capi::DiplomatWrite* write);

    void fatoora_PendingXmlSignature_destroy(PendingXmlSignature* self);

    } // extern "C"
} // namespace capi
} // namespace

inline diplomat::span<const uint8_t> fatoora::PendingXmlSignature::prehash() const DIPLOMAT_LIFETIME_BOUND {
    auto result = fatoora::capi::fatoora_PendingXmlSignature_prehash(this->AsFFI());
    return diplomat::span<const uint8_t>(result.data, result.len);
}

inline diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>> fatoora::PendingXmlSignature::finish_der(diplomat::span<const uint8_t> signature) {
    std::string output;
    diplomat::capi::DiplomatWrite write = diplomat::WriteFromString(output);
    auto result = fatoora::capi::fatoora_PendingXmlSignature_finish_der(this->AsFFI(),
        {signature.data(), signature.size()},
        &write);
    return result.is_ok ? diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::string>(std::move(output))) : diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}
template<typename W>
inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> fatoora::PendingXmlSignature::finish_der_write(diplomat::span<const uint8_t> signature, W& writeable) {
    diplomat::capi::DiplomatWrite write = diplomat::WriteTrait<W>::Construct(writeable);
    auto result = fatoora::capi::fatoora_PendingXmlSignature_finish_der(this->AsFFI(),
        {signature.data(), signature.size()},
        &write);
    return result.is_ok ? diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::monostate>()) : diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>> fatoora::PendingXmlSignature::finish_raw(diplomat::span<const uint8_t> signature) {
    std::string output;
    diplomat::capi::DiplomatWrite write = diplomat::WriteFromString(output);
    auto result = fatoora::capi::fatoora_PendingXmlSignature_finish_raw(this->AsFFI(),
        {signature.data(), signature.size()},
        &write);
    return result.is_ok ? diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::string>(std::move(output))) : diplomat::result<std::string, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}
template<typename W>
inline diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>> fatoora::PendingXmlSignature::finish_raw_write(diplomat::span<const uint8_t> signature, W& writeable) {
    diplomat::capi::DiplomatWrite write = diplomat::WriteTrait<W>::Construct(writeable);
    auto result = fatoora::capi::fatoora_PendingXmlSignature_finish_raw(this->AsFFI(),
        {signature.data(), signature.size()},
        &write);
    return result.is_ok ? diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Ok<std::monostate>()) : diplomat::result<std::monostate, std::unique_ptr<fatoora::BindingError>>(diplomat::Err<std::unique_ptr<fatoora::BindingError>>(std::unique_ptr<fatoora::BindingError>(fatoora::BindingError::FromFFI(result.err))));
}

inline const fatoora::capi::PendingXmlSignature* fatoora::PendingXmlSignature::AsFFI() const {
    return reinterpret_cast<const fatoora::capi::PendingXmlSignature*>(this);
}

inline fatoora::capi::PendingXmlSignature* fatoora::PendingXmlSignature::AsFFI() {
    return reinterpret_cast<fatoora::capi::PendingXmlSignature*>(this);
}

inline const fatoora::PendingXmlSignature* fatoora::PendingXmlSignature::FromFFI(const fatoora::capi::PendingXmlSignature* ptr) {
    return reinterpret_cast<const fatoora::PendingXmlSignature*>(ptr);
}

inline fatoora::PendingXmlSignature* fatoora::PendingXmlSignature::FromFFI(fatoora::capi::PendingXmlSignature* ptr) {
    return reinterpret_cast<fatoora::PendingXmlSignature*>(ptr);
}

inline void fatoora::PendingXmlSignature::operator delete(void* ptr) {
    fatoora::capi::fatoora_PendingXmlSignature_destroy(reinterpret_cast<fatoora::capi::PendingXmlSignature*>(ptr));
}


#endif // fatoora_PendingXmlSignature_HPP
