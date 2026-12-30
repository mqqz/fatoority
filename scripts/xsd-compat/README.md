# XSD compatibility probe

The production validator uses pinned `xsd-schema` 0.4.1. This follows the XSD boundary
agreed in [issue #4](https://github.com/mqqz/fatoority/issues/4).
Bundled schema files and frozen SDK fixtures remain unchanged.

From the repository root, with libxml2 and Clang development dependencies:

```sh
cargo run --locked --manifest-path scripts/xsd-compat/Cargo.toml > /tmp/fatoora-xsd-compat.json
cargo test --locked --manifest-path scripts/xsd-compat/Cargo.toml
cargo clippy --locked --manifest-path scripts/xsd-compat/Cargo.toml --all-targets -- -D warnings
cargo fmt --manifest-path scripts/xsd-compat/Cargo.toml --check
```

This independent workspace compares the public production validator, raw upstream
validation against the original schemas, and libxml. It verifies all fixture
manifest hashes before validation. Captured SDK XSD verdicts are checked separately
from libxml. Minimal datatype examples use raw upstream validation.

The Rust CI workflow runs the tests. One of them fails when the production validator
or raw upstream validation disagrees with any of the 452 captured SDK verdicts. Do not
lower that number or edit a captured verdict to make it pass. The other test checks
unresolved IDREFs, forward references, and rejection of empty and truncated documents.

The command deliberately exits **1** for any difference or raw upstream minimal
failure, including the documented difference below. Read `sdk_mismatches` and the
individual results before interpreting the exit status as a migration failure.

## Validated results (2026-12-29)

These are the results of the upgrade to `xsd-schema` 0.4.1. Four cases with far years were
captured after it, and both validators agree with the SDK on them too: 452/452.

| Check | Result |
| --- | --- |
| Frozen artifact checksums | 3,380 verified |
| Tracked XML fixtures plus targeted mutations | 634 + 12 = 646 |
| Production versus captured SDK XSD verdicts | 448/448 agree |
| Raw upstream versus captured SDK XSD verdicts | 448/448 agree |
| libxml versus captured SDK XSD verdicts | 447/448 agree |
| Production versus libxml | 645/646 agree |
| Raw upstream minimal datatype cases | 14/14 expected outcomes |

The only production/libxml difference is `ksa-dates/issue-time-whitespace`:
production, raw upstream and the frozen SDK accept it; libxml rejects it.

With `xsd-schema` 0.2.2, production gave the same verdict for all 646 cases, but raw
upstream agreed with the SDK in 445 of 448. It refused a quantity of 10^40 in
`division-large-divisor`, `division-large-divisor-no-zeros` and `division-tiny-price`,
and a direct `xs:decimal` value of 10^40. Production had a workaround for the four
bundled CCTS decimal families. Upstream now checks decimals of any size, so the
workaround is gone.

`current-evidence.json` records the summary counts, the differing case, the three
overflow cases, and schema/input inventory hashes. `evidence.json`
preserves the earlier pre-fix PR #20 baseline (441/448 SDK agreement and eight
libxml differences); it is historical evidence, not the current result.

Production regressions in `fatoora-core/src/invoice/validation/schema_tests.rs`
cover all four decimal families, lexical errors, huge values, tiny fractions,
CDATA/entities, attributes, children, wildcard extensions, type overrides, and
the existing digit-string serial-number constraint.
