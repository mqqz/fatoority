#ifndef _NATIVE_IssuanceOutcome_HPP
#define _NATIVE_IssuanceOutcome_HPP

#include "IssuanceOutcome.d.hpp"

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

inline _native::capi::IssuanceOutcome _native::IssuanceOutcome::AsFFI() const {
    return static_cast<_native::capi::IssuanceOutcome>(value);
}

inline _native::IssuanceOutcome _native::IssuanceOutcome::FromFFI(_native::capi::IssuanceOutcome c_enum) {
    switch (c_enum) {
        case _native::capi::IssuanceOutcome_Incomplete:
        case _native::capi::IssuanceOutcome_Passed:
        case _native::capi::IssuanceOutcome_Rejected:
            return static_cast<_native::IssuanceOutcome::Value>(c_enum);
        default:
            std::abort();
    }
}
#endif // _NATIVE_IssuanceOutcome_HPP
