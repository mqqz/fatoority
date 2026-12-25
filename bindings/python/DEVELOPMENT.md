# Developing the Python bindings

The package wraps Diplomat-generated native bindings with the public `fatoora`
Python API. See [Diplomat bindings](../../docs/development/diplomat.md) for the
generation workflow. For installing and using the package, see the
[README](README.md).

## Development (uv)

```bash
uv venv
uv pip install .
```

## Build a wheel (uv)

```bash
uv build --wheel
```

## Wheels (CI)

- GitHub Actions uses `cibuildwheel` to produce platform wheels in `dist/` (wheel-only publishing).
- See `.github/workflows/python.yml` for the build matrix.

## Notes

- The build step compiles `fatoora-ffi` with `cargo build -p fatoora-ffi --release`.
- The shared library is bundled into the Python package.
- Building the native extension requires CMake and a C++20 compiler. Nanobind is
  pinned in the build dependencies. Reinstall the package after native changes.
- ZATCA API responses are exposed via owned objects with read-only properties (no JSON payloads).
- Errors are raised as `FatooraError` subclasses, one per `ErrorKind` (such as `InvalidInputError` or `NetworkError`). Each exception exposes `.code`, `.kind`, `.message`, and `.details`, a dictionary containing structured validation issues or diagnostics. Unknown codes raise plain `FatooraError` with `.kind` set to `None`.
- Reinstall the package after changes; the extension loads its bundled shared library.

## Examples

```bash
python examples/load_lib.py
python examples/invoice_basic.py
python examples/invoice_parse.py
```

## Tests

```bash
uv pip install -e .[dev]
SKIP_ZATCA_LIVE_API=1 uv run pytest tests
```

## Public API snapshot

The public surface is recorded in `tests/public_api.json`; regenerate it after an
intentional change with `python tests/test_public_api.py --update`.
