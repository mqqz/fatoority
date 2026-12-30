#ifndef fatoora_IssuanceOutcome_HPP
#define fatoora_IssuanceOutcome_HPP

#include "IssuanceOutcome.d.hpp"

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

inline fatoora::capi::IssuanceOutcome fatoora::IssuanceOutcome::AsFFI() const {
    return static_cast<fatoora::capi::IssuanceOutcome>(value);
}

inline fatoora::IssuanceOutcome fatoora::IssuanceOutcome::FromFFI(fatoora::capi::IssuanceOutcome c_enum) {
    switch (c_enum) {
        case fatoora::capi::IssuanceOutcome_Incomplete:
        case fatoora::capi::IssuanceOutcome_Passed:
        case fatoora::capi::IssuanceOutcome_Rejected:
            return static_cast<fatoora::IssuanceOutcome::Value>(c_enum);
        default:
            std::abort();
    }
}
#endif // fatoora_IssuanceOutcome_HPP
