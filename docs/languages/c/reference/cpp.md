---
title: C++ Headers Reference
description: Use fatoority from C++17. Compiling and linking, results and errors, automatic cleanup, optional values and enums.
---

# C++

The archive also has C++ headers. They free objects for you, and use `std::string` and
`std::optional`. You need C++17 or later.

## Compile and link

In the unpacked [archive](https://github.com/mqqz/fatoority/releases):

```sh
c++ -std=c++17 -Iinclude/diplomat-cpp main.cpp -L. -lfatoora_ffi -o main
LD_LIBRARY_PATH=. ./main
```

You do not need `fatoora.c`. If you want the C functions in a C++ program instead, compile
`fatoora.c` as C and link the object file.

## Calling functions

A function that can fail returns a `diplomat::result`. Check it with `is_ok()`, then move the
value out:

```cpp
#include "fatoora/BindingError.hpp"
#include "fatoora/Xml.hpp"
#include <iostream>
#include <utility>

int main() {
    auto result = fatoora::Xml::validate("<Invoice></Invoice>");
    if (!result.is_ok()) {
        auto error = std::move(result).err().value();
        std::cerr << error->code() << ": " << error->message() << '\n';
        return 1;
    }
    std::cout << "valid\n";
}
```

This invoice is empty, so the program prints an error. The codes are the same as in
[C](errors.md).

There is a header for each type, such as `fatoora/InvoiceBuilder.hpp`. The names are those of the
C functions, without the prefix: `fatoora_xml_validate` is `fatoora::Xml::validate`.

## Values

| Value | C++ type |
| --- | --- |
| Object | `std::unique_ptr`, which frees it |
| Text, as output | `std::string` |
| Optional text | `std::optional<std::string>` |
| Amount, quantity or rate | Text, such as `"15.25"` |
| Choice | `fatoora::Environment::Simulation`, `fatoora::VatCategory::Standard` and so on |
| Optional status | `std::optional<fatoora::ReportingStatus>`. The function that ends in `_raw` gives you ZATCA's text. |
| Invoice flags | `uint8_t`. `fatoora::InvoiceFlag(fatoora::InvoiceFlag::Export).bit()` gives you one flag. |
| Bytes | A span that belongs to the `Bytes` object, so keep that alive |

Two values are an error when they are missing. Ask first:

- `cleared_invoice_xml()`: call `cleared_invoice_xml_present()`
- `zatca_key_signature()`: call `zatca_key_signature_present()`

The rules for [objects that are used up](package.md#ownership) and for
[threads](package.md#threads-and-safety) are the same as in C.
