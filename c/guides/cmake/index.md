# CMake

Source: https://docs.fatoority.com/c/guides/cmake/

Add fatoority to a desktop application, a point-of-sale terminal or a server that you build
with CMake, in C or in C++. You need CMake 3.16 or later.

## Set up the project

Extract the [archive for your platform](https://github.com/mqqz/fatoority/releases/tag/v0.9.0)
into a folder named `fatoora` inside your project, and put
[`quickstart.c`](https://docs.fatoority.com/assets/examples/sdk/c/quickstart.c) next to it.

Save this as `CMakeLists.txt` ([download](https://docs.fatoority.com/assets/examples/sdk/c/CMakeLists.txt)):

```cmake
cmake_minimum_required(VERSION 3.16)
project(zatca_demo LANGUAGES C)

# The unpacked fatoora-ffi-* archive.
set(FATOORA_DIR "${CMAKE_SOURCE_DIR}/fatoora"
    CACHE PATH "Folder of the fatoority archive")
# On Windows, this finds the import library fatoora_ffi.dll.lib.
find_library(FATOORA_LIBRARY NAMES fatoora_ffi fatoora_ffi.dll
    PATHS "${FATOORA_DIR}" NO_DEFAULT_PATH REQUIRED)

add_library(fatoora STATIC "${FATOORA_DIR}/src/fatoora.c")
target_include_directories(fatoora PUBLIC "${FATOORA_DIR}/include")
target_link_libraries(fatoora PUBLIC "${FATOORA_LIBRARY}")

add_executable(quickstart quickstart.c)
target_link_libraries(quickstart PRIVATE fatoora)

# Windows looks for the DLL next to the program.
if(WIN32)
    add_custom_command(TARGET quickstart POST_BUILD
        COMMAND "${CMAKE_COMMAND}" -E copy_if_different
            "${FATOORA_DIR}/fatoora_ffi.dll" "$<TARGET_FILE_DIR:quickstart>")
endif()

```

Then download a practice certificate and key. They are public, so use them only for testing:

```sh
curl -O https://docs.fatoority.com/assets/examples/certificate.pem
curl -O https://docs.fatoority.com/assets/examples/private-key.pem
```

Build and run it:

**Linux, macOS**

```sh
cmake -S . -B build
cmake --build build
./build/quickstart
```

**Windows**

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

The archive also has [C++17 headers](https://docs.fatoority.com/c/reference/cpp/), which free every object for you. They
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
([download](https://docs.fatoority.com/assets/examples/sdk/c/signing.cpp)):

```cpp
// Sign invoice.xml with the C++ headers, and save the result as signed.xml.
#include "fatoora/BindingError.hpp"
#include "fatoora/InvoiceSigner.hpp"
#include <fstream>
#include <iostream>
#include <iterator>
#include <stdexcept>
#include <string>
#include <utility>

// Returns the value of a result, or throws the error of the library.
template <typename Result>
auto value(Result result) {
    if (result.is_ok()) return std::move(result).ok().value();
    auto error = std::move(result).err().value();
    throw std::runtime_error("error " + std::to_string(error->code()) +
                             ": " + error->message());
}

std::string read(const char *path) {
    std::ifstream file(path, std::ios::binary);
    if (!file) throw std::runtime_error(std::string("cannot read ") + path);
    return {std::istreambuf_iterator<char>(file), {}};
}

int main() {
    try {
        // Create one signer when your program starts, and reuse it.
        auto signer = value(fatoora::InvoiceSigner::from_pem(
            read("certificate.pem"), read("private-key.pem")));
        std::string xml = value(signer->sign_xml(read("invoice.xml")));
        std::ofstream("signed.xml", std::ios::binary) << xml;
        std::cout << "Saved signed.xml\n";
    } catch (const std::exception &error) {
        std::cerr << error.what() << '\n';
        return 1;
    }
}

```

Download the sample invoice, then build as before. The program prints `Saved signed.xml`:

```sh
curl -O https://docs.fatoority.com/assets/examples/invoice.xml
```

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
  [sign with an HSM](https://docs.fatoority.com/c/guides/external-signing/). Do not install it as a plain file.
- In C, check every `FatooraStatus`, and free every object once, also after an error.
- Send invoices to ZATCA from a background thread. The calls block, and a slow network
  should not slow down the sale.

## Next

- [Get credentials and report](https://docs.fatoority.com/c/guides/api/)
- [Ownership and threads](https://docs.fatoority.com/c/reference/package/#ownership)
- [Go live](https://docs.fatoority.com/c/guides/go-live/)
