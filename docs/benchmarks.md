# Benchmarks

Benchmarks compare Fatoority with the official ZATCA SDK on local fixtures.
CLI process timings and warm C# and Java API timings measure different workloads.

## CLI hashing

CLI invoice hashing benchmark results:
- `bench/cli/results/hash_bench.md`
<!-- bench-table-start -->
| Command | Mean [ms] | Min [ms] | Max [ms] | Relative |
|:---|---:|---:|---:|---:|
| `ZATCA SDK` | 537.8 ± 8.6 | 522.0 | 549.1 | 187.35 ± 12.59 |
| `fatoora-cli` | 2.9 ± 0.2 | 2.4 | 3.6 | 1.00 |
<!-- bench-table-end -->

The actual script for the benchmark is located at `bench/cli/hash_bench.sh`

Set `FATOORA_CLI` to the official SDK executable path and optionally
`FATOORITY_CLI` to this project's `fatoora` executable. The script otherwise
uses the local release or debug build for this project.

## C# / .NET

Measured on Linux x86_64 with an AMD Ryzen 7 7800X3D, .NET SDK 8.0.425,
and Release builds on 2026-10-12. Each value is the median milliseconds per
warm call across seven batches after 15 warmup calls.

| Operation | Invoice | Official .NET SDK | Fatoority | Speedup |
| --- | --- | ---: | ---: | ---: |
| Hash | Simplified | 2.487 ms | 0.176 ms | 14.1× |
| Hash | Standard | 2.851 ms | 0.336 ms | 8.5× |
| Sign | Simplified | 13.630 ms | 0.875 ms | 15.6× |
| Sign | Standard | 15.423 ms | 1.366 ms | 11.3× |
| Validate | Simplified | 265.453 ms | 5.940 ms | 44.7× |
| Validate | Standard | 264.568 ms | 5.992 ms | 44.2× |

Both implementations matched expected hashes, and both signing outputs passed
official validation. Both validators accepted the same frozen signed documents.
The official SDK's external CEN/KSA rules match our pinned rule sources.

These timings include public API costs: XML parsing, credential parsing in the
official signing method, and JSON result parsing in our validator. Our signer
reuses parsed credentials. They describe these fixtures on this machine;
large invoices, concurrency, HTTP, memory use, and other platforms were not
measured.

Fresh-process medians, including startup and one simplified-invoice operation:

| Operation | Official .NET SDK | Fatoority |
| --- | ---: | ---: |
| Hash | 120 ms | 50 ms |
| Sign | 248 ms | 51 ms |
| Validate | 1,260 ms | 184 ms |

See the [C# benchmark harness](https://github.com/mqqz/fatoority/tree/main/bench/dotnet)
for reproduction commands and the
[recorded results](https://github.com/mqqz/fatoority/blob/main/bench/dotnet/results/2026-10-12/report.md)
for raw samples, binary hashes, and measurement details.

## Java

Measured on Linux x86_64 with an AMD Ryzen 7 7800X3D, OpenJDK 11.0.25 for both
implementations, and a Rust release build on 2026-12-24. Each value is the
median milliseconds per warm call across seven batches, after warming up for at
least 15 calls and 3 seconds.

| Operation | Invoice | Official Java SDK | Fatoority | Speedup |
| --- | --- | ---: | ---: | ---: |
| Hash | Simplified | 0.535 ms | 0.185 ms | 2.9× |
| Hash | Standard | 0.644 ms | 0.352 ms | 1.8× |
| Sign | Simplified | 4.226 ms | 0.956 ms | 4.4× |
| Sign | Standard | 5.230 ms | 1.521 ms | 3.4× |
| Validate | Simplified | 112.819 ms | 5.995 ms | 18.8× |
| Validate | Standard | 111.658 ms | 6.196 ms | 18.0× |

Both implementations matched expected hashes, both signing outputs passed
official validation, and both validators accepted the same frozen signed
documents.

The official SDK documents only its command-line tool, so the harness calls the
jar's hashing, signing and validation service classes directly; the CLI and the
official .NET SDK use the same classes. Both signers reuse parsed key material.
Official validation re-reads its configured certificate and predecessor hash and
logs each stage on every call, as its CLI does. Validation passes when there
are warnings but no errors, the official CLI's rule. The official Java SDK is
much faster than the official .NET SDK, which runs the same Java code through
IKVM, so the Java speedups are smaller than the C# ones.

Fresh-process medians, including JVM startup and one simplified-invoice
operation:

| Operation | Official Java SDK | Fatoority |
| --- | ---: | ---: |
| Hash | 528 ms | 166 ms |
| Sign | 599 ms | 153 ms |
| Validate | 1,263 ms | 268 ms |

See the [Java benchmark harness](https://github.com/mqqz/fatoority/tree/main/bench/java)
for reproduction commands and the
[recorded results](https://github.com/mqqz/fatoority/blob/main/bench/java/results/2026-12-24/report.md)
for raw samples, binary hashes, and measurement details.
