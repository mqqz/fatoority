#ifndef fatoora_InvoiceOperation_D_HPP
#define fatoora_InvoiceOperation_D_HPP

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
    enum InvoiceOperation {
      InvoiceOperation_Reporting = 0,
      InvoiceOperation_Clearance = 1,
      InvoiceOperation_Compliance = 2,
      InvoiceOperation_StandardReporting = 3,
    };

    typedef struct InvoiceOperation_option {union { InvoiceOperation ok; }; bool is_ok; } InvoiceOperation_option;
} // namespace capi
} // namespace

namespace fatoora {
/**
 * The kind of invoice request a response answers, which decides how to read it.
 */
class InvoiceOperation {
public:
    enum Value {
        /**
         * Reporting of a simplified invoice.
         */
        Reporting = 0,
        /**
         * Clearance of a standard invoice.
         */
        Clearance = 1,
        /**
         * A compliance check.
         */
        Compliance = 2,
        /**
         * Reporting of a standard invoice while ZATCA has disabled clearance. Unlike for a
         * simplified invoice, HTTP 409 is an error.
         */
        StandardReporting = 3,
    };

    InvoiceOperation(): value(Value::Reporting) {}

    // Implicit conversions between enum and ::Value
    constexpr InvoiceOperation(Value v) : value(v) {}
    constexpr operator Value() const { return value; }
    // Prevent usage as boolean value
    explicit operator bool() const = delete;

    inline fatoora::capi::InvoiceOperation AsFFI() const;
    inline static fatoora::InvoiceOperation FromFFI(fatoora::capi::InvoiceOperation c_enum);
private:
    Value value;
};

} // namespace
#endif // fatoora_InvoiceOperation_D_HPP
