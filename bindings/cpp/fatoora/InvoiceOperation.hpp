#ifndef fatoora_InvoiceOperation_HPP
#define fatoora_InvoiceOperation_HPP

#include "InvoiceOperation.d.hpp"

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include <memory>
#include <functional>
#include <optional>
#include <cstdlib>
#include "../diplomat_runtime.hpp"


namespace fatoora {
namespace capi {

} // namespace capi
} // namespace

inline fatoora::capi::InvoiceOperation fatoora::InvoiceOperation::AsFFI() const {
    return static_cast<fatoora::capi::InvoiceOperation>(value);
}

inline fatoora::InvoiceOperation fatoora::InvoiceOperation::FromFFI(fatoora::capi::InvoiceOperation c_enum) {
    switch (c_enum) {
        case fatoora::capi::InvoiceOperation_Reporting:
        case fatoora::capi::InvoiceOperation_Clearance:
        case fatoora::capi::InvoiceOperation_Compliance:
        case fatoora::capi::InvoiceOperation_StandardReporting:
            return static_cast<fatoora::InvoiceOperation::Value>(c_enum);
        default:
            std::abort();
    }
}
#endif // fatoora_InvoiceOperation_HPP
