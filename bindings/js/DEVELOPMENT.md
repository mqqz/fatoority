# Developing the JavaScript / TypeScript package

ES modules backed by Diplomat 0.17.0 and WebAssembly. For installing and using
the package, see the [README](README.md).

## Build and test

Run from the repository root:

```sh
rustup target add wasm32-unknown-unknown
cargo install diplomat-tool --version 0.17.0 --locked
npm ci --prefix bindings/js
python3 scripts/generate_bindings.py
python3 scripts/build_js.py
npm run check --prefix bindings/js
node bindings/js/tests/runtime.test.mjs
python3 scripts/check_js_package.py
```

Build a local tarball with `npm pack` in `bindings/js`. Version tags publish the tested package to npm through GitHub Actions.

## WASM build

If you set `RUSTFLAGS` or `CARGO_ENCODED_RUSTFLAGS`, retain `--cfg getrandom_backend="custom"`: these override `.cargo/config.toml` and otherwise break the WASM random backend.

The WASM build uses getrandom's custom backend with Web Crypto. `check-wasm-imports.mjs` fails the build if the module needs any host function that the package does not supply, such as a JS clock or the wasm-bindgen runtime. Native transport and clock behavior use the normal Rust dependencies.

## WASM size

The measured file is 3.972 MB raw and 1.695 MB gzipped. `scripts/build_js.py` selects `wasm-release` (`opt-level = "z"`, LTO, one codegen unit and symbol stripping), runs pinned Binaryen `wasm-opt -Oz`, and rejects artifacts above 4.05 MB raw or 1.8 MB gzip.

The file grew by 0.3 MB with `xsd-schema` 0.4, which has more validation code. These would make it smaller, but were tried and left out: more `wasm-opt` passes (49 KB for 45 seconds more in each build), our own reader for CSR properties (156 KB, but `java-properties` is safer), and schemas without their documentation (121 KB, but the schemas stay complete and unmodified).

The 15 UBL schemas originally totalled 2,996,782 bytes. WASM embeds them with lossless compression; each build verifies that decompression reproduces every source byte. Unicode regex behavior remains enabled. Run `python3 scripts/check_wasm_size.py --json` to inspect code/data sections and transfer size. Schema compilation still requires decompressed data in memory.
