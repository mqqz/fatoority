# fatoora-ffi: C ABI for the Fatoority ZATCA Phase 2 SDK

The C ABI of [Fatoority](https://github.com/mqqz/fatoority), an open-source SDK
for Saudi Arabian e-invoicing (Fatoora). It exposes invoice building, signing,
offline validation, QR codes, CSR generation and the ZATCA clearance and
reporting APIs to C, C++ and any language with a C foreign-function interface.

**Looking for a ready-made package?** Use one of these instead of this crate:

| Language | Package |
| --- | --- |
| Rust | [`fatoora-core`](https://crates.io/crates/fatoora-core) |
| Python | [`fatoority` on PyPI](https://pypi.org/project/fatoority/) |
| JavaScript / TypeScript | [`fatoority` on npm](https://www.npmjs.com/package/fatoority) |
| C# / .NET | [`Fatoority` on NuGet](https://www.nuget.org/packages/Fatoority) |
| Kotlin / Java / Android | [`com.fatoority:fatoority` on Maven Central](https://central.sonatype.com/artifact/com.fatoority/fatoority) |
| Dart / Flutter | [`fatoority` on pub.dev](https://pub.dev/packages/fatoority) |
| Command line | [`fatoora-cli`](https://crates.io/crates/fatoora-cli) |

> Fatoority is not affiliated with or endorsed by ZATCA (Zakat, Tax and Customs Authority).

## Use from C or C++

Download the `fatoora-ffi-*` archive for your platform from
[GitHub Releases](https://github.com/mqqz/fatoority/releases) and extract it. It
contains the shared library, the C header `include/fatoora.h` with its adapter
`src/fatoora.c`, C++ headers under `include/diplomat-cpp` (namespace `fatoora`)
and examples under `examples/c`.

On Linux, from the extracted directory:

```sh
cc -std=c11 -Iinclude app.c src/fatoora.c -L. -lfatoora_ffi -Wl,-rpath,'$ORIGIN' -o app
c++ -std=c++17 -Iinclude/diplomat-cpp app.cpp -L. -lfatoora_ffi -Wl,-rpath,'$ORIGIN' -o app-cpp
```

Keep the shared library beside the executable. On Windows, link the supplied
import library and keep the DLLs from the archive beside your executable.

The [C API reference](https://docs.fatoority.com/reference/bindings/c/) covers
strings, errors, ownership and named-field options.

## Build from source

```sh
cargo build -p fatoora-ffi --release --locked
```

The library is written to `target/release/`. The generated headers are checked in
to the [repository](https://github.com/mqqz/fatoority/tree/main/bindings) under
`bindings/c` and `bindings/cpp`; Cargo does not regenerate them.

## License

Licensed under either the [MIT License](https://github.com/mqqz/fatoority/blob/main/LICENSE-MIT)
or the [Apache License, Version 2.0](https://github.com/mqqz/fatoority/blob/main/LICENSE-APACHE),
at your option. The compiled library also contains schemas and ZATCA-derived
validation rules under their upstream terms; see
[THIRD_PARTY_NOTICES.md](https://github.com/mqqz/fatoority/blob/main/THIRD_PARTY_NOTICES.md).
