# Contributing

Source: https://docs.fatoority.com/contributing/

Bug reports, documentation fixes, tests, and code improvements are welcome. For a large API or behavior change, [open an issue](https://github.com/mqqz/fatoority/issues) first so the approach can be discussed before implementation.

## Set up a checkout

Install stable Rust and Git, then run:

```sh
git clone https://github.com/mqqz/fatoority.git
cd fatoority
cargo check --workspace --locked
```

Ordinary builds and tests need neither Java, an installed ZATCA SDK, nor a system XML library. Language-binding work needs additional tools; see [binding development](https://docs.fatoority.com/development/diplomat/).

## Find the right place

| Directory | Contents |
| --- | --- |
| `fatoora-core/` | Invoice model, signing, XML, validation and API client |
| `fatoora-cli/` | Command-line interface |
| `fatoora-ffi/` | Shared bridge for language bindings |
| `bindings/` | Language facades, packages and their tests |
| `docs/` | Guides and reference pages |
| `interop/` | Programs that use the crate from outside: an application with every workflow, and a PKCS#11 token |
| `bench/` and `fuzz/` | Benchmark harnesses and fuzz targets |

## Make and check a change

Keep changes focused. Add a regression test for a bug, and update the relevant guide or reference when public behavior changes.

Run these checks from the repository root:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
SKIP_ZATCA_LIVE_API=1 cargo test --workspace --all-features --locked -- --skip doc_example_api
```

The test command skips live ZATCA requests. Local HTTP tests still need loopback networking. Start with the test for the behavior you changed, then run the workspace checks before submitting.

| If you changed… | Also check… |
| --- | --- |
| A binding or shared bridge | [Generation, language tests and installed packages](https://docs.fatoority.com/development/diplomat/) |
| Validation, signing or XML behavior | [Validation and SDK compatibility tests](https://docs.fatoority.com/development/business-rules/) |
| A public Rust API, or a Rust example in the guides | `cargo test --manifest-path interop/consumer/Cargo.toml`. It uses only the public API, runs the examples, and is not part of the workspace. |
| Documentation | The documentation build below |
| Performance-sensitive code | The relevant harness in [`bench/`](https://github.com/mqqz/fatoority/tree/main/bench) |

### Keep coverage up

CI measures coverage with `cargo llvm-cov` and reports it to Codecov. The `codecov/patch` check must pass: the lines a pull request adds or changes need at least the project's existing coverage (about 98%), so new code ships with tests that exercise it, including its error paths. Check before pushing:

```sh
SKIP_ZATCA_LIVE_API=1 cargo llvm-cov --locked --all-features --workspace --lcov --output-path lcov.info -- --skip doc_example_api
```

To find the lines without a test:

- Open `lcov.info` in your editor's coverage view, or run `cargo llvm-cov report --html` for a report in the browser.
- If the check fails in CI, the Codecov report of the pull request lists the exact lines.
- Codecov counts an error closure that never runs, such as `.map_err(|e| ...)` on its own line, as missed. An older
  local toolchain may show it as hit.

To fix them:

- Prefer a test over an exclusion.
- When a branch cannot be reached, such as an encoder failure that the types already rule out, put it in one small shared
  helper instead of a closure at every call site.

### Fuzzing and property tests

- The fuzz crate (`fuzz/`) is outside the workspace. Run `cargo check --locked --bins` there after changing a public Rust
  API that it uses. See [`fuzz/README.md`](https://github.com/mqqz/fatoority/blob/main/fuzz/README.md).
- For longer property tests, set `PROPTEST_CASES=10000` when running the relevant test.
- Keep minimized regression inputs and failure seeds.

### Mark code for backward compatibility

Code that exists only for users or saved data of an earlier version is removed before 1.0.

- Put a plain comment `COMPAT(1.0): <what still depends on it>; <what to remove or change>.` where the removal starts,
  above the documentation comment and never in it. One comment is enough for a group.
- `git grep "COMPAT(1.0)"` lists them all. A test fails for `#[deprecated]` in Rust without one. Nothing checks the other
  languages, so look there yourself.
- Code for ZATCA, its SDK or invoices of other software is not backward compatibility.

## Edit the documentation

The site is one landing page plus one small site per language, all built from the
same pages.

```sh
python3 -m venv .venv
.venv/bin/python -m pip install -r docs/requirements.txt
.venv/bin/python scripts/build_docs.py --serve
```

On Windows, use the executables under `.venv\Scripts`. The command builds every
site, checks it and serves it at `http://localhost:8000/`. While you edit, rebuild
one language with `scripts/build_docs.py --lang python`. A full build fails on a broken
link, and on a page that mentions another language.

| Folder | Contents |
| --- | --- |
| `docs/` | The landing page and the contributor pages |
| `docs/sdk/` | Pages shared by every language |
| `docs/languages/<language>/` | Pages for one language; they replace a shared page with the same path |
| `docs/assets/examples/` | Every program the guides show |
| `docs/languages.yml` | Names, run commands and the current version |

In a shared page, put anything that differs in a tab named after the language. The
build keeps only the reader's tab, without showing any tabs. Combine names, as in
`=== "Kotlin, Java"`, and use `=== "Other languages"` for the rest. For a page that
only some languages have, add `languages: [python, rust]` to its front matter.

| In a page | Result |
| --- | --- |
| `{{ example("signing") }}` | Where to save the example, its code and the command to run it |
| `{{ recipe("credit-note") }}` | One section of the language's `recipes` example |
| `{{ api("Certificate.from_pem") }}` | The name in the reader's language, checked against the package |
| `{{ language }}`, `{{ version }}` | The language's name, the current release |

Two labels make a table easier to scan. Write the outcome of a request to ZATCA as `**Accepted**{ .fy-accepted }`, with
`fy-duplicate`, `fy-rejected` or `fy-unknown` for the others, and mark a new feature with `**New in 0.9**{ .fy-new }`.

The build also writes a Markdown copy of every page, `index.md`, and one `llms-full.txt` per language, for AI tools. So
use Markdown instead of raw HTML. To keep a page out of search engines, add `noindex: true` to its front matter.

Type names in code link to the API reference on their own. The reference for
Python, JavaScript, C#, Kotlin, Java and C is generated from the bindings; Rust and Dart link to
docs.rs and pub.dev. After an API change there, run `scripts/docs/refresh_inventory.py`.

Write for someone who is new to e-invoicing. A guide does one thing: the goal, the
code, how to run it, what you should see, and where to go next. Facts and options belong
in the reference. Run `scripts/check_docs_examples.py` after changing an example. It uses
the published packages and skips what they do not have yet; add `--local` to build the packages
from your checkout and run everything.

## Choose the target branch

Open your pull request against `next`, where the next release is prepared. `main` holds the released version. GitHub
proposes `main`, so change the base branch when you open the pull request.

CI runs [`cargo-semver-checks`](https://github.com/obi1kenobi/cargo-semver-checks) on `fatoora-core` and `fatoora-ffi`
against the released `v0.9.0` tag. A breaking change to the public Rust API is reported on a pull request into `next`, and
fails the check on a pull request into any other branch. To run it locally:

```sh
cargo install --locked cargo-semver-checks@0.51.0
cargo semver-checks -p fatoora-core --baseline-rev v0.9.0
cargo semver-checks -p fatoora-ffi --baseline-rev v0.9.0
```

The baseline is built from the git tag, so your checkout needs the `v0.9.0` tag (`git fetch --tags`).

## Submit a pull request

Explain the problem, the resulting behavior and how you checked it. Include any remaining limitations. CI runs additional platform and package checks; a local pass does not replace those checks.

CI runs only the jobs whose inputs changed:

- Each language workflow reports one check, such as `dart-ok`. It fails if any of its jobs failed, and is skipped when the
  pull request does not touch that package.
- On pull requests and on `main`, the C#, Kotlin and Dart workflows build and test on Linux. They share one cached Linux
  library, built without LTO, that is only rebuilt when the Rust code changes.
- Their Windows, macOS, iOS and Android jobs run every Monday, on version tags, on `release/*` branches, and when a pull
  request changes that package's platform build files. Other pull requests still compile the Rust code for Android.

If your change could behave differently on another platform, such as a TLS, linking or `target_os` change, run all
platforms on your branch:

```sh
gh workflow run dart.yml --ref your-branch
```

`kotlin.yml`, `dotnet.yml` and `python.yml` work the same way.

Follow the [code of conduct](https://github.com/mqqz/fatoority/blob/main/CODE_OF_CONDUCT.md). Original contributions are licensed under both MIT and Apache-2.0. Identify third-party material and retain its licenses and notices. For security reports, use the [security policy](https://docs.fatoority.com/security/).

Release maintainers can follow the [release checklist](https://docs.fatoority.com/development/releases/).

## Background notes

These pages record why the library works as it does. They are not in the menu:

- [Developer experience audit](https://docs.fatoority.com/development/developer-experience/): which workflows of an application are supported and tested
- [HTTP client defaults](https://docs.fatoority.com/development/http-client/): the reasons for the timeouts, limits and proxy rules
- [Invoice hash](https://docs.fatoority.com/development/invoice-hash-evidence/): every public name that reads or calculates the hash
