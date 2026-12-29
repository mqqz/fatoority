# Developing the C# / .NET bindings

For installing and using the package, see the [README](README.md).

## Build and test

From the repository root, with Rust, Python 3.11+, and the .NET 8 SDK installed:

```sh
python3 scripts/check_dotnet.py
python3 scripts/package_dotnet.py --output-dir dist/dotnet
python3 scripts/check_dotnet.py --package-dir dist/dotnet
```

The checker copies the native library beside the test executable. The package
check creates a fresh consumer using a local NuGet source, without a project
reference or native library search-path overrides. `DOTNET` and `CARGO_TARGET_DIR`
can select alternate tool and build locations.

Local packaging includes the host RID. CI tests Linux, Windows, and macOS, then
combines their native artifacts into one package. Only platforms represented in
the package are supported. CI uploads a `nuget` artifact. Version tags publish that tested artifact to
NuGet.org through trusted publishing after all platform consumers pass. For a locally built package:

```sh
dotnet add package Fatoority --version 0.9.0 --source /absolute/path/to/dist/dotnet
```

Release `linux-x64` assets are built and tested on glibc 2.28 (AlmaLinux 8).
They require glibc 2.28 or newer; musl/Alpine is not included. Locally built
packages inherit the build host's libc requirements.

## Regenerate

The generator uses `mqqz/diplomat` commit
`2687a45709a8dbce5ac018a0c4704d45da680c72`: upstream Diplomat after 0.17.0 plus
the opt-in `dotnet.diplomat_str_as_string` configuration (upstream PR #1294), which
maps `&DiplomatStr` parameters to `string`, and optional string returns
(`DiplomatWrite` methods returning `Option<()>`) as `string?`. `generate_dotnet.py` keeps string
inputs on a strict UTF-8 encoder, so unpaired surrogates throw.

```sh
python3 scripts/install_dotnet_generator.py
python3 scripts/generate_dotnet.py
python3 scripts/generate_dotnet.py --check
```

Installation tests the backend and installs into `.tools/diplomat-fork`.
It leaves the upstream generator on PATH for other languages.
`DIPLOMAT_TOOL_DOTNET` overrides the C# generator path. The combined
`scripts/generate_bindings.py --check` checks C# as well as the other bindings.
Edit generator inputs or the fork, then regenerate; do not edit generated C#.

`generate_dotnet.py` post-processes the fork's output into the public API rather
than wrapping it, so each class keeps the generated handle, disposal and lifetime
code. The pass turns scalar getters into properties, merges each
`x_present`/`x` pair into one `string?` property, turns each length and index into
one list of plain `<Class>Data` records, copies native byte buffers into `byte[]`, maps every decimal the Rust FFI parses or returns to
`decimal` (derived from `fatoora-ffi` and `fatoora-core` sources), and throws
`FatooraException` subclasses from `src/Errors.cs`. Hand-written support code lives in
`src/`; it contains no per-type wrappers.

The .NET contracts cover encoding, optional strings, structured errors, disposal,
binary copies, keys, invoice signing, hashes against frozen SDK
fixtures, prepared requests, response decoding, and owned snapshots. These tests
run locally without contacting ZATCA.
