---
title: C Library Reference
description: How the fatoority C library works. Compiling and linking, return values, text and byte ownership, enums, and thread safety.
---

# C library

Download the archive for your platform from the
[releases](https://github.com/mqqz/fatoority/releases). Always use the header and the library
from the same release.

## Platforms

| Archive | Platform |
| --- | --- |
| `fatoora-ffi-x86_64-unknown-linux-gnu.tar.gz` | Linux on x86-64, with glibc 2.28 or later, as in Ubuntu 20.04, Debian 10 and RHEL 8. Alpine is not supported. |
| `fatoora-ffi-aarch64-apple-darwin.tar.gz` | macOS on Apple silicon |
| `fatoora-ffi-x86_64-pc-windows-msvc.zip` | Windows on x86-64, with the [Microsoft Visual C++ runtime](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist) for x64 |

On an older Linux, [build the library from source](https://github.com/mqqz/fatoority/tree/main/fatoora-ffi#build-from-source).

## In the archive

| File | Use |
| --- | --- |
| `include/fatoora.h` | The only header you include |
| `include/generated/` | Headers that `fatoora.h` needs. Do not call these functions yourself: they do not check enum values. |
| `src/fatoora.c` | Compile this together with your program |
| The shared library | Link to it, and install it next to your program |
| `include/diplomat-cpp/` | Headers for [C++](cpp.md) |

## Compile and link

In the unpacked archive:

```sh
cc -std=c11 -Iinclude main.c src/fatoora.c -L. -lfatoora_ffi -o main
LD_LIBRARY_PATH=. ./main
```

The second line is for Linux. On macOS, use `DYLD_LIBRARY_PATH`. On Windows, put the DLL next to
your program. For Visual Studio, and for shipping your program, see [CMake](../guides/cmake.md).

## Calling functions

Every function that can fail returns a `FatooraStatus` and writes its result through a pointer:

```c
#include "fatoora.h"
#include <stdio.h>

int main(void) {
    FatooraError *error = NULL;
    bool valid = false;
    FatooraStatus status = fatoora_xml_validate("<Invoice></Invoice>", &valid, &error);
    if (status != FATOORA_OK) {
        fprintf(stderr, "error %d: %s\n", (int)status, fatoora_error_message(error));
        fatoora_error_free(error);
        return 1;
    }
    puts("valid");
    return 0;
}
```

This invoice is empty, so the program prints an error.

Only read the result after `FATOORA_OK`. Every call sets its result to `NULL` or zero first, so
free an old value before you use the same variable again. You can pass `NULL` for the error if the
status is enough. See [Errors](errors.md).

## Values

| Value | C type |
| --- | --- |
| Text, as input | `const char *`, in UTF-8. The library does not keep the pointer after the call. |
| Text, as output | `char *`. Free it with `fatoora_string_free`. |
| Optional text | `NULL` when it is missing. An empty string is not missing. |
| Amount, quantity or rate | Text, such as `"15.25"`, without an exponent or spaces |
| Object | A pointer. Free it with its own function, such as `fatoora_signed_invoice_free`. |
| Bytes, as output | `FatooraBytes *`. Free it with `fatoora_bytes_free`. The data belongs to it, so copy it first. |
| Choice | An enum, such as `FatooraEnvironment`. Any other value is `FATOORA_INVALID_INPUT`. |
| Optional number or status | The value and a `bool *has_value` |
| Invoice flags | An integer. Combine the `FATOORA_FLAG_` values with `|`. |

A status that this version does not know ends in `_UNKNOWN`. The function that ends in `_raw`
gives you ZATCA's text.

## Ownership

- You own every object and every text you get, except the message and details of an error. Those
  belong to the error.
- What you got from an object stays valid after you free the object itself.
- Free `NULL` as often as you like. Free anything else once, with the function of the library and
  never with `free`.
- Building uses up the builder, signing uses up the finalized invoice, and
  `fatoora_signed_invoice_into_xml` uses up the signed invoice, even when they fail. Using them
  again is an error, but you still have to free them.

## Threads and safety

Do not use one object in two threads at the same time if one of the calls changes it, uses it up
or frees it. The library cannot check your pointers: a wrong one, or freeing something twice, can
crash your program.

`FATOORA_INTERNAL` means a bug in the library. Free the objects of that call and do not use them
again.
