---
title: Developing language bindings
description: Regenerate fatoority bindings and run native, language-specific and installed-package checks.
---

# Binding development

Use this page when changing the shared bridge or a language package. Installation and application code belong in the [language guides](/).

## Change the API once

1. Implement the behavior and its tests in `fatoora-core`.
2. Expose it in the appropriate `fatoora-ffi/src` bridge: `crypto.rs`, `invoice.rs`, or `api.rs`. Shared errors and input conversion live in `common.rs`.
3. Regenerate the bindings. Update a handwritten facade when it needs language-specific conversion or resource handling.
4. Test the affected language and its installed package. Update public examples and reference documentation.

Preserve exact decimals, absent versus empty values, structured errors and ownership on failure. Test consumed objects, returned children after parent disposal, and concurrent close where relevant. Test HTTP behavior against a local server.

### Rename or deprecate a method

Keep the old bridge method, let it call the new one, and add it to `DEPRECATED` in `scripts/deprecations.py`. If no single method replaces it, add it to `UNREPLACED` with a text that says what to do. The generators then mark it as deprecated in JavaScript, C#, Kotlin, Dart and the C header. Mark the handwritten Python, JavaScript and Dart members yourself.

A zero-argument method that returns a value becomes a property. A name that starts with `compute` stays a method, which tells the reader that it does work on each call.

### Return a list

The bridge has no lists of objects. Give it an `x_len` method and a method for the item at an index, and add the pair to
`scripts/bridge_lists.py`; the generators stop without it. C#, Kotlin and Java then have one read-only list, and JavaScript a method that returns an array. The
length and the index are marked as deprecated there, and stay the interface in C and C++. Python and Dart build their
lists in their own facades.

In C# and Kotlin the items are plain copies, so nobody has to release them. A new kind of item, or of an object inside
one, also goes into `DATA`, which generates its `<Class>Data`. Its members get their documentation from the bridge or
from `scripts/dart_docs.py`.

A method that takes one of these objects gets an overload for the copy, so an item can go into another invoice. For
this the copy keeps the exact value, from `to_json` in the bridge. Such a class needs `to_json` and `from_json` there.

### Take a time

A time argument is RFC 3339 text in the bridge. C#, Kotlin and JavaScript convert their own time type to it and leave
the rules, such as Riyadh time and whole seconds for the issue time, to Rust.

### Return strings

Strings leave the bridge through a `&mut DiplomatWrite` argument; no binding sees a string handle.

| Value | FFI shape | Bindings |
| --- | --- | --- |
| Required | `fn x(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>>`, written with `common::write` | A plain string; errors throw |
| Optional, cannot fail | `fn x(&self, out: &mut DiplomatWrite) -> Option<()>`, written with `common::write_optional` | A nullable string |
| Optional, can fail | `fn x_present(&self) -> bool` (or `Result<bool, Box<BindingError>>`) plus a required-string `x` that fails when the value is absent | One nullable string `x`; errors throw |

A nullable string is `str | None`, `string | null`, `String?`, `string?`, `std::optional<std::string>`, or a `NULL` C string. The generated code frees the write buffer on both paths.

`Option<()>` has no error channel, and Diplomat cannot express `Result<Option<()>, E>`. Before reaching for a pair, argue the error away:

- Write NUL as-is. `write_optional` never fails; the C facade rejects a string containing NUL itself, and the other languages return it unchanged.
- Index into a list with a `_len` getter plus an index method returning a required string, as `PaymentMeans::instruction_note_at` and `ZatcaStageReport::evaluated_assertion` do. An out-of-range index is an error, not an absent value.

Use an `x_present`/`x` pair only when computing the value can fail, as decoding `ValidationResponse::cleared_invoice_xml` can, or when the object can be consumed, as `SignedInvoice::zatca_key_signature` can. The C, C#, Kotlin and JavaScript generators recognize the pair by name: they call `x_present` first, return null when it is false, and hide `x_present`. The Python facade does the same with `_invoke_optional`. Raw `x` fails when the value is absent, so callers of the raw C++ and Kotlin (`com.fatoora.raw`) classes check `x_present` first.

## Generate and verify

Generated files are checked in. Edit the bridge or generator, then regenerate; do not edit generated output directly.

Install the pinned generators once:

```sh
cargo install diplomat-tool --version 0.17.0 --locked
python3 scripts/install_dotnet_generator.py
python3 scripts/install_kotlin_generator.py
python3 scripts/install_dart_generator.py
```

The installer scripts select the required fork revisions. Then run:

```sh
python3 scripts/generate_bindings.py
python3 scripts/generate_bindings.py --check
cargo test -p fatoora-ffi --locked
```

The combined check covers all generators, including C#, Kotlin and Dart. It skips Dart, with a message, when the Dart generator is not installed; the other tools are required. For work confined to a handwritten language facade, run that package's checks below without regenerating unchanged bridge code.

## Check the affected package

=== "C and C++"

    Install a C11 and C++17 compiler alongside Rust and Python. Run:

    ```sh
    python3 scripts/check_native_bindings.py
    python3 scripts/check_c_reference.py
    python3 scripts/check_c_examples.py
    ```

    These compile native callers and exercise ownership, errors and examples. The API example's check does not submit an invoice.

    The public C facade is generated from the native headers. Change `scripts/generate_c_facade.py` or `scripts/c_facade_runtime.c` when adjusting that facade, then run the combined generation check.

=== "Python"

    Source builds require Python development headers, CMake, a C++20 compiler and Rust. In an activated virtual environment:

    ```sh
    python -m pip install "./bindings/python[dev]"
    python -m pytest bindings/python/tests
    python -m pip wheel --no-deps ./bindings/python -w /tmp/fatoority-wheels
    ```

    Install the resulting wheel in a fresh environment and run `bindings/python/tests/wheel_smoke.py`. Keep the source package off `PYTHONPATH` so the check uses the installed package and its bundled native library.

    Add facade regressions for decimal conversion, exceptions, lifetime handling or GIL behavior when those contracts change.

=== "JavaScript"

    Install Node.js 22+, npm and the Rust WASM target:

    ```sh
    rustup target add wasm32-unknown-unknown
    npm ci --prefix bindings/js
    python3 scripts/build_js.py
    npm run check --prefix bindings/js
    node bindings/js/tests/runtime.test.mjs
    npx --prefix bindings/js playwright install chromium
    node bindings/js/tests/browser.mjs
    python3 scripts/check_js_package.py
    ```

    Use the build script so optimization and artifact-size checks run consistently. The checks cover declarations, runtime behavior, browser loading and an installed npm package.

    `bindings/js/http.mjs` replaces the generated `HttpResponse` with a plain object, and makes both decoders of a `RenewalRequest` return the union of the package root.

    In the generated classes `new` throws a `TypeError` that names the factories, or the methods that return such an object. `scripts/generate_bindings.py` writes it for every class with a handle, so a new one needs nothing. Only if the way to make a new object is a method of another object, such as `InvoiceBuilder.build`, add it to `MAIN_PRODUCERS` in `scripts/generate_js_facade.py`.

    `scripts/generate_bindings.py` also runs `scripts/generate_js_facade.py`, which derives `bindings/js/members.mjs` (the property and optional-string tables `patch.mjs` applies) and `bindings/js/raw.d.mts` (the adapted declarations) from the generated JavaScript. Change that script, not its output, to adjust which getters are properties.

=== "C#"

    Install the .NET SDK required by [`bindings/dotnet`](https://github.com/mqqz/fatoority/tree/main/bindings/dotnet), plus Rust and Python. Run:

    ```sh
    python3 scripts/generate_dotnet.py --check
    python3 scripts/check_dotnet.py
    ```

    To test an already built NuGet package as well, pass `--package-dir dist/dotnet`. Keep disposal, optional results, byte copies and error ownership covered by the package tests.

=== "Kotlin and Java"

    Install the JDK required by [`bindings/kotlin`](https://github.com/mqqz/fatoority/tree/main/bindings/kotlin), plus Rust and Python. Use the checked-in Gradle wrapper:

    ```sh
    python3 scripts/generate_kotlin.py --check
    python3 scripts/build_kotlin.py
    bindings/kotlin/gradlew -p bindings/kotlin test -PnativeDir="$PWD/target/jvm-release"
    python3 scripts/check_kotlin.py
    ```

    The package check uses a fresh Java consumer. Android changes also need the Android build and emulator checks described in `bindings/kotlin/DEVELOPMENT.md`. Preserve both language interfaces when changing factories, optional values or exceptions.

=== "Dart"

    Install Dart 3.10 or later, plus Rust and Python. Run:

    ```sh
    python3 scripts/generate_dart.py --check
    python3 scripts/build_dart.py
    cd bindings/dart
    dart pub get
    dart analyze --fatal-infos
    dart test
    ```

    The generated raw bindings stay private in `lib/src/raw`. `scripts/dart_facade.py` writes the public classes from them and fails on a class, method or type its tables do not mention, so a bridge change needs a decision there: `RESOURCES` have `dispose()`, `HANDLES` are small inputs that need none, `VALUES` are plain Dart data that can be passed back as inputs, and `SNAPSHOTS` are read-only plain Dart data. A public member also needs documentation, from the bridge or from `scripts/dart_docs.py`. The client, errors and XML functions are written by hand.

    To test the package as users get it, build it with `python3 scripts/package_dart.py OUTPUT --target linux_x64` and run `python3 scripts/check_dart_package.py OUTPUT`. The Android, iOS and desktop app checks run in `dart.yml`.

## Before submitting

Run the [workspace checks](../contributing.md#make-and-check-a-change), review generated diffs, and test the packaged library rather than only a build-tree import. Include the relevant license and notice files when changing packaging. Platform-specific changes need their platform CI results.
