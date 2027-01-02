---
title: Release checklist
description: Prepare and verify a fatoority release across Rust, Python, JavaScript, C#, JVM, Dart and native packages.
---

# Release checklist

This page is for maintainers publishing a release. A version tag starts independent publication workflows for crates.io, PyPI, npm, NuGet, Maven Central, pub.dev and native release assets. Merging a release PR does not publish packages.

## Prepare the candidate

Create a `release/<version>` branch. Keep one version across all packages:

| Update | Files |
| --- | --- |
| Rust packages and internal dependencies | The three crate manifests and root `Cargo.lock` |
| Python | `bindings/python/pyproject.toml` and `bindings/python/uv.lock` |
| JavaScript | `bindings/js/package.json` and `bindings/js/package-lock.json` |
| C# | `bindings/dotnet/Fatoora.csproj` |
| Kotlin and Java | `bindings/kotlin/build.gradle.kts` |
| Dart | `bindings/dart/pubspec.yaml`, and a heading for the version in `bindings/dart/CHANGELOG.md` |
| Changelog | The heading `## [<version>] - Unreleased` in `CHANGELOG.md` |
| Install guides | `README.md`, `bindings/kotlin/README.md`, and `DEVELOPMENT.md` of Kotlin and C# |
| Independent Rust workspaces | `fuzz/Cargo.lock`, `interop/pkcs11/Cargo.lock` and `scripts/xsd-compat/Cargo.lock` |

`scripts/check_release.py` fails until all of these have the same version.

After publication, set the new version in `docs/languages.yml` and in the example projects under `docs/assets/examples/`, run `scripts/package_journey_examples.py`, and run `scripts/docs/refresh_inventory.py`. The docs examples run against the published packages, so this cannot happen before the release. The release checker requires the example projects to have the version of `docs/languages.yml`. For 0.9.0, also replace the deprecated invoice hash names in those examples; 0.8.0 does not have the new ones. Also set the new tag as `SEMVER_BASELINE` in `.github/workflows/rust.yml` and in the [contributing guide](../contributing.md#choose-the-target-branch).

Refresh the numbers that age in the [benchmarks](../benchmarks.md), with the version, date and machine beside each:

- the size that each library adds to a .NET app
- the CLI hashing times, with `bench/cli/hash_bench.sh`, which updates its table on the page
- the C# and Java times, if hashing, signing or validation changed. Keep the old results and add a folder with the new date.

Avoid unrelated dependency upgrades. Add a curated changelog entry, including migration instructions for changed public contracts. Leave the release date as `Unreleased` until publication.

## Prepare the 1.0 migration

Version 1.0 removes the [code for backward compatibility](../contributing.md#mark-code-for-backward-compatibility). `git grep "COMPAT(1.0)"` lists it, and `scripts/check_release.py` refuses 1.0.0 or later while any is left.

### Migrate callers on 0.9 first

| Old usage | Replacement |
| --- | --- |
| Invoice-level VAT setter or Python builder argument | Drop the no-op. Keep the VAT category on each line and document adjustment. |
| Invoice-level VAT getter | Read the VAT breakdown from the totals. Read the first line explicitly if that was the intent. |
| Rust builder identifier methods | Append identifiers with `Party::identifier` in order before setting the party. Keep the flat binding methods that append to the current party. |
| `LineItem::from_totals` and `try_from_parts` | Use `LineItem::builder()` with `line_net_amount` and, only when supplied, `line_vat_amount`. |
| `hash_xml`, invoice `hash` and binding aliases | Use `compute_invoice_hash` on the same XML or invoice. For the stored signed hash use `invoice_hash` (Dart `invoiceHash` replaces `signedHash`). |
| Free XML parse functions | Use `from_xml` or `from_file` on the same invoice type and import `invoice::ParseError`. |
| Prepared request `decode(status, body)` | Pass the whole response to `decode_response` so the decoder sees headers and body completeness. Check the renewal outcome before reading credentials. |
| Deprecated length and index methods in managed bindings | Use the generated list. Keep the raw accessors that implement it. |

Check deployments for `FATOORA_ZATCA_BASE_URL` before retiring its startup error. Configure the intended endpoint on the client and verify the destination with a prepared request before enabling sends.

Remove deprecated methods and corresponding generator entries together in a dedicated 1.0 change. Regenerate the bindings, review the public API and ABI differences, and run the installed-package tests with migrated callers. Keep the first-line helper while serialization still needs it.

### Migrate stored data separately

- Keep original signed XML and backups of saved records. Inventory the writer version and format before changing readers. Test old JSON and binary fixtures with the old reader first.
- For credentials without a kind, establish compliance or production from trusted provisioning records. For old binary records use `LegacyCsidCredentials` and the corresponding conversion. Save typed credentials again under the same protection and verify the kind and environment on reload.
- For invoices, compare adjustment entries, VAT groups, totals and hashes after migration. Stop on aggregate-only discounts or charges without a known allocation. Never silently discard them or infer their tax category from the first line.
- Before changing the five legacy invoice fields, provide a tested conversion path or an explicit rejection for each older format. Change positional binary readers and writers together. Test that unknown legacy JSON fields cannot cause silent loss. Document which versions the new reader refuses and retain the old reader for recovery.

## Validate before tagging

Run the [workspace checks](../contributing.md#make-and-check-a-change), [affected binding checks](diplomat.md) and the following commands. Substitute the intended release tag:

```sh
python3 scripts/check_release.py --tag v0.9.0
python3 -m unittest discover -s scripts/tests -v
cargo doc --workspace --no-deps --locked
cargo package --workspace --list
cargo publish --workspace --locked --dry-run
```

The release checker requires Python 3.11+; workspace publication requires Cargo 1.90+. Package verification can require registry access. Fix failures rather than bypassing verification.

The documentation examples normally run against the published packages, without those that need the new version. On `release/*` branches the job `local-examples` runs all of them with packages built from the candidate. To do the same on your machine:

```sh
python3 scripts/check_docs_examples.py --local
```

This needs the tools of every language, with Java 17 or newer, and the Rust target `wasm32-unknown-unknown`. A language without its tools is skipped, so read the output. For Gradle, `GRADLE="$PWD/bindings/kotlin/gradlew"` is enough. It sends nothing to ZATCA: examples that call it are only compiled.

Inspect packages for expected code, schemas, native libraries, headers and licenses. Test installed packages in fresh consumers. Run `python3 scripts/check_xml_free_artifacts.py <artifact paths>` on the built native archives and wheels. Wait for the candidate's platform and package CI checks, and recheck the final commit after changes. Pull requests from `release/*` branches run every platform job; other pull requests mostly run on Linux, so do not tag from a branch with another name.

## Check publication access

Confirm registry ownership and credentials without printing secret values. Versions must be unused at each destination.

| Destination | Publication setup |
| --- | --- |
| crates.io | `CARGO_REGISTRY_TOKEN` with access to all three crates |
| PyPI | Trusted publisher for `python.yml` and the `pypi` environment |
| npm | `NPM_TOKEN` with access to `fatoority` |
| NuGet | Trusted publisher for `dotnet.yml` |
| Maven Central | Verified namespace, Central token and signing key |
| pub.dev | Automated publishing for `dart.yml`, and the repository variable `PUB_DEV_PUBLISH` set to `true` |

The publication workflows in `.github/workflows/` define the registry configuration.

### First pub.dev release

pub.dev only accepts automated publishing for a package that already exists, so publish
the first version by hand. After tagging, download the `dart-package` artifact from the
tag's `dart.yml` run, extract it outside the repository and run `dart pub publish` in it.
Publishing from `bindings/dart` does not work: the native libraries are not in Git.

Then open the package's Admin tab on pub.dev and enable publishing from GitHub Actions
for this repository with the tag pattern `v{{version}}`. Set `PUB_DEV_PUBLISH` to
`true` in the repository variables. Later tags publish on their own.

## Publish and verify

After the release PR is reviewed and merged, tag the exact tested commit. Replace the version and commit below:

```sh
git tag -a v0.9.0 TESTED_COMMIT_SHA -m "Release v0.9.0"
git push origin v0.9.0
```

Check each registry and native release asset independently. Verify installation in fresh consumers and the docs.rs build, then publish the curated release notes and date. An uploaded artifact or one green workflow is not proof that every package was published.

The native archives and the npm package carry signed build provenance. Check both:

```sh
gh release download v0.9.0 --pattern 'fatoora-*' --dir release
for file in release/*; do gh attestation verify "$file" --repo mqqz/fatoority; done
npm view fatoority dist.attestations
```

## Recover a partial release

Keep the tag fixed. Check which versions exist and whether a registry deployment is still pending before retrying. Resume only missing publications from that same commit.

The sequential Cargo publisher can stop on an already-published crate; do not blindly rerun it. npm, NuGet and Central support workflow-specific retries on the existing tag. pub.dev rejects a version that exists, so rerun its job only if the version is missing. For Central, inspect the deployment status before uploading another bundle. Published versions are immutable; a code fix needs a new version.
