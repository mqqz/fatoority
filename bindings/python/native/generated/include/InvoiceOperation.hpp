#ifndef _NATIVE_InvoiceOperation_HPP
#define _NATIVE_InvoiceOperation_HPP

#include "InvoiceOperation.d.hpp"

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include <memory>
#include <functional>
#include <optional>
#include <cstdlib>
#include "diplomat_runtime.hpp"


namespace _native {
namespace capi {

} // namespace capi
} // namespace

inline _native::capi::InvoiceOperation _native::InvoiceOperation::AsFFI() const {
    return static_cast<_native::capi::InvoiceOperation>(value);
}

inline _native::InvoiceOperation _native::InvoiceOperation::FromFFI(_native::capi::InvoiceOperation c_enum) {
    switch (c_enum) {
        case _native::capi::InvoiceOperation_Reporting:
        case _native::capi::InvoiceOperation_Clearance:
        case _native::capi::InvoiceOperation_Compliance:
        case _native::capi::InvoiceOperation_StandardReporting:
            return static_cast<_native::InvoiceOperation::Value>(c_enum);
        default:
            std::abort();
    }
}
#endif // _NATIVE_InvoiceOperation_HPP
