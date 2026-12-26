---
title: Add ZATCA E-Invoicing to a CMake Project in C or C++
description: Link the fatoority library to a C or C++ application with CMake, ship it with your program, and keep the ZATCA invoice chain safe.
---

# CMake

Add fatoority to a desktop application, a point-of-sale terminal or a server that you build
with CMake.

## Set up the project

Extract the [archive for your platform](https://github.com/mqqz/fatoority/releases/tag/v{{ version }})
into a folder named `fatoora` inside your project, and put
[`quickstart.c`](/assets/examples/sdk/c/quickstart.c) next to it.

Save this as `CMakeLists.txt` ([download](/assets/examples/sdk/c/CMakeLists.txt)):

```cmake
--8<-- "docs/assets/examples/sdk/c/CMakeLists.txt"
```

Then download a practice certificate and key. They are public, so use them only for testing:

{{ files("certificate.pem", "private-key.pem") }}

Build and run it on Linux or macOS:

```sh
cmake -S . -B build
cmake --build build
./build/quickstart
```

You should see:

```text
Net: 100 SAR, VAT: 15 SAR, payable: 115 SAR
...
Local ZATCA validation: passed
Saved signed.xml
```

To use it in your own program, link the `fatoora` target:

```cmake
target_link_libraries(your_app PRIVATE fatoora)
```

For the C++ headers, link the shared library only, and add `fatoora/include/diplomat-cpp` to
the include folders. See [C++](../reference/cpp.md).

## Ship the library

Your program needs the shared library when it runs. CMake sets the path for the build folder
only, so install the library next to your program:

- **Linux:** set `INSTALL_RPATH` of your program to `$ORIGIN`.
- **macOS:** set `INSTALL_RPATH` to `@loader_path`.
- **Windows:** put the DLL in the same folder as the `.exe`.

Also ship `THIRD_PARTY_NOTICES.md` and the `licenses` folder from the archive.

## Before production

- Create one signer when your program starts, and reuse it. Free it at the end.
- Keep the counter and the last hash in your database, and lock them while you issue an
  invoice.
- Check every `FatooraStatus`, and free every object once, also after an error.
- Send invoices to ZATCA from a background thread. The calls block, and a slow network
  should not slow down the sale.

## Next

- [Get credentials and report](api.md)
- [Ownership and threads](../reference/package.md#ownership)
- [Go live](go-live.md)
