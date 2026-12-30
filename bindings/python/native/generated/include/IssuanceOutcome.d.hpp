#ifndef _NATIVE_IssuanceOutcome_D_HPP
#define _NATIVE_IssuanceOutcome_D_HPP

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
    enum IssuanceOutcome {
      IssuanceOutcome_Incomplete = 0,
      IssuanceOutcome_Passed = 1,
      IssuanceOutcome_Rejected = 2,
    };

    typedef struct IssuanceOutcome_option {union { IssuanceOutcome ok; }; bool is_ok; } IssuanceOutcome_option;
} // namespace capi
} // namespace

namespace _native {
/**
 * How the checks before issuance ended.
 */
class IssuanceOutcome {
public:
    enum Value {
        /**
         * Validation stopped before every check was complete, so nothing is established: the
         * invoice is neither passed nor rejected.
         */
        Incomplete = 0,
        /**
         * Every check completed and none found an error.
         */
        Passed = 1,
        /**
         * The checks ran and at least one found an error.
         */
        Rejected = 2,
    };

    IssuanceOutcome(): value(Value::Incomplete) {}

    // Implicit conversions between enum and ::Value
    constexpr IssuanceOutcome(Value v) : value(v) {}
    constexpr operator Value() const { return value; }
    // Prevent usage as boolean value
    explicit operator bool() const = delete;

    inline _native::capi::IssuanceOutcome AsFFI() const;
    inline static _native::IssuanceOutcome FromFFI(_native::capi::IssuanceOutcome c_enum);
private:
    Value value;
};

} // namespace
#endif // _NATIVE_IssuanceOutcome_D_HPP
