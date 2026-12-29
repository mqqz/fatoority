---
title: Add ZATCA E-Invoicing to a CMake Project in C or C++
description: Link the fatoority library to a C or C++ application with CMake, ship it with your program, and keep the ZATCA invoice chain safe.
---

# CMake

Add fatoority to a desktop application, a point-of-sale terminal or a server that you build
with CMake, in C or in C++. You need CMake 3.16 or later.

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

Build and run it:

=== "Linux, macOS"

    ```sh
    cmake -S . -B build
    cmake --build build
    ./build/quickstart
    ```

=== "Windows"

    ```powershell
    cmake -S . -B build -A x64
    cmake --build build --config Release
    .\build\Release\quickstart.exe
    ```

    You need Visual Studio, or its Build Tools, with the C++ workload. The archive is for x64 and
    has the import library `fatoora_ffi.dll.lib`, which `CMakeLists.txt` links.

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

## Use it from C++

The archive also has [C++17 headers](../reference/cpp.md), which free every object for you. They
do not need `fatoora.c`, so link the shared library only. Add this to `CMakeLists.txt`:

```cmake
enable_language(CXX)
add_executable(signing signing.cpp)
target_compile_features(signing PRIVATE cxx_std_17)
target_include_directories(signing PRIVATE
    "${FATOORA_DIR}/include/diplomat-cpp")
target_link_libraries(signing PRIVATE "${FATOORA_LIBRARY}")
```

On Windows, the program goes into the same folder as `quickstart.exe`, where the build already puts the DLL.

This program signs an invoice. Save it as `signing.cpp`
([download](/assets/examples/sdk/c/signing.cpp)):

```cpp
--8<-- "docs/assets/examples/sdk/c/signing.cpp"
```

Download the sample invoice, then build as before. The program prints `Saved signed.xml`:

{{ files("invoice.xml") }}

## Ship the library

Your program needs the shared library when it runs. CMake sets the path for the build folder
only, so install the library next to your program:

| System | What to do |
| --- | --- |
| Linux | Set `INSTALL_RPATH` of your program to `$ORIGIN`. |
| macOS | Set `INSTALL_RPATH` of your program to `@loader_path`. |
| Windows | Put `fatoora_ffi.dll` in the same folder as the `.exe`. |

On Windows the DLL also needs the
[Microsoft Visual C++ runtime](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist)
for x64. Not every computer has it, so let your installer run `vc_redist.x64.exe`. Without it,
Windows says that `VCRUNTIME140.dll` was not found.

Also ship `THIRD_PARTY_NOTICES.md` and the `licenses` folder from the archive.

## Before production

- Create one signer when your program starts, and reuse it. Free it at the end.
- Keep the counter and the last hash in your database, and lock them while you issue an
  invoice.
- Keep the private key in protected storage, for example encrypted with DPAPI on Windows, or
  [sign with an HSM](external-signing.md). Do not install it as a plain file.
- In C, check every `FatooraStatus`, and free every object once, also after an error.
- Send invoices to ZATCA from a background thread. The calls block, and a slow network
  should not slow down the sale.

## Next

- [Get credentials and report](api.md)
- [Ownership and threads](../reference/package.md#ownership)
- [Go live](go-live.md)
