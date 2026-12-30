# Java SDK benchmark — 2026-12-30

Local comparison of Fatoority a57c289ef734ef9e192c8d61cfddc9c47b7dff4a (Java
calling the Kotlin/Java bindings) and the downloaded ZATCA Java SDK 238-R3.4.8
(jar SHA-256 48abeb828d453ef6fafba792fddbbb2701da5c7018c24bde918853e80ff5d530).

AMD Ryzen 7 7800X3D, Linux x86_64; OpenJDK 11.0.25 for both implementations
(the official SDK supports Java 11–14); harness built with OpenJDK 17.0.21.1 and
Gradle 8.11.1, targeting Java 11; rustc 1.101.0 release build. Default HotSpot JIT
settings. Single-threaded callers, sequential measurements on a shared
workstation. No CPU pinning or isolated-host controls.

## Warm calls

Median milliseconds per operation over seven batches, after warmup of at least
15 calls and 3 seconds. Adaptive batch size targets 200 ms, capped at 1,000
iterations; official validation uses two calls per batch. Raw samples and
iteration counts are in final-results.log.

| Invoice | Operation | Official ms | Fatoority ms | Official / Fatoority |
|---|---|---:|---:|---:|
| simplified | hash | 0.472 | 0.177 | 2.7x |
| simplified | sign | 4.408 | 1.005 | 4.4x |
| simplified | validate | 122.532 | 1.296 | 94.6x |
| standard | hash | 0.655 | 0.351 | 1.9x |
| standard | sign | 4.833 | 1.465 | 3.3x |
| standard | validate | 105.520 | 1.200 | 87.9x |

## Fresh process

Median wall-clock milliseconds over five fresh JVMs per implementation,
alternating implementations. Includes JVM launch, class loading, fixture reads,
selected operation setup, one call, output and exit. Uses the simplified
fixture. OS filesystem cache remains warm; these are not cold-disk measurements.

| Operation | Official ms | Fatoority ms |
|---|---:|---:|
| hash | 471.5 | 156.5 |
| sign | 575.1 | 146.2 |
| validate | 1196.0 | 200.8 |

## Change since the previous run

The first validation of a new process took 262.6 ms on 25 December
([2026-12-25 results](../2026-12-25/report.md)) and takes 200.8 ms now. Warm validation went from
1.322 and 1.384 ms to 1.296 and 1.200 ms. Hashing and signing moved only slightly.

The code in between updates the schema validator (xsd-schema 0.4.1), and this run used Rust 1.101.0
instead of 1.98.0. We did not measure the effect of each.

## Workload and correctness

- Frozen sdk-parity simplified and standard invoices: unsigned XML 4,568 / 8,680
  bytes; signed XML 12,086 / 16,122 bytes.
- Both hash implementations matched the frozen expected digest on every call.
- Both signing implementations used the same certificate and private key. An
  untimed preflight checked hashes of both signed outputs and verified both with
  the official validator.
- Validation timed exactly the same sdk-signed.xml files, with the same
  certificate and predecessor hash. Both validators passed them. The official
  `Result.isValid()` is false when there are only warnings (BR-KSA-98 on the
  simplified invoice; BR-KSA-15, -19 and -69 on the standard one), so the
  harness applies the official CLI's rule: passed when valid, or when there are
  warnings and no errors.
- API surface: the official SDK documents only its CLI. The harness calls the
  jar's `HashingGenerationServiceImpl`, `SigningServiceImpl` and
  `ValidationProcessorImpl` directly, which the CLI and the official .NET SDK
  also use. Both sides receive XML strings and parse them internally. The
  official signer receives a parsed `PrivateKey` and a Base64 certificate on
  each call; Fatoority reuses an `InvoiceSigner`. File I/O and key-format
  conversion are excluded from warm calls.
- Official validation reads its configured certificate and predecessor hash
  files and writes per-stage log4j output on every call; both are part of the
  measured API. Fatoority returns a native report whose validity flag is read
  through JNA.
- first_ms in warm logs is diagnostic only. Use the separate fresh-process
  results for startup comparisons.
- No HTTP, concurrency, memory, large-invoice, or Windows/macOS benchmark was
  performed. These ratios describe these API calls and fixtures on this
  machine.

## Comparison with the C# results

The official Java SDK runs these operations much faster than the official .NET
SDK did in the [C# run of the same day](../../../dotnet/results/2026-12-30/report.md),
which executes the same Java code through IKVM. The two runs used different
runtimes and harness settings, so compare ratios within a run rather than
absolute times across runs.

## Validation rule sources

The harness points the official SDK's configuration at the archive's
`Data/Rules/Schematrons` files, the same external CEN and KSA stylesheets the
C# run verified against our pinned profile:

- CEN: 378a7a4d697aa96e05edb4649ab4536b33546b8e288453324a5668c3e15735b0
- KSA: 3312e1938829b8972dacf19a3d933deeb97cb71c7e982c56a434b76cc0e5f0c4

## Reproduce

See [the harness README](../../README.md) for setup and run commands. The
official SDK and toolchains are not included. New runs default to an ignored
output directory and do not replace these records.
