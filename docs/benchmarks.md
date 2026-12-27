---
title: ZATCA SDK Benchmarks
description: How fast fatoority hashes, signs and validates ZATCA e-invoices next to ZATCA's official .NET and Java SDKs, and how the times were measured.
---

# Benchmarks

Benchmarks compare Fatoority with the official ZATCA SDK on local fixtures.
CLI process timings and warm C# and Java API timings measure different workloads.

The C# and Java tables measure the unreleased code after 0.8.0, which validates
faster. In earlier runs, before that change, a warm validation took about 6 ms:
about 44× the speed of the official .NET SDK and 18× the official Java SDK.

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

Measured on Linux x86_64 with an AMD Ryzen 7 7800X3D, .NET SDK 8.0.428,
and Release builds on 2026-12-25. Each value is the median milliseconds per
warm call across seven batches after 15 warmup calls.

| Operation | Invoice | Official .NET SDK | Fatoority | Speedup |
| --- | --- | ---: | ---: | ---: |
| Hash | Simplified | 2.469 ms | 0.171 ms | 14.4× |
| Hash | Standard | 2.922 ms | 0.323 ms | 9.1× |
| Sign | Simplified | 13.837 ms | 0.923 ms | 15.0× |
| Sign | Standard | 15.395 ms | 1.448 ms | 10.6× |
| Validate | Simplified | 266.381 ms | 1.273 ms | 209.3× |
| Validate | Standard | 279.267 ms | 1.353 ms | 206.4× |

Both implementations matched expected hashes, and both signing outputs passed
official validation. Both validators accepted the same frozen signed documents.
The official SDK's external CEN/KSA rules match our pinned rule sources.

These timings include public API costs: XML parsing, credential parsing in the
official signing method, and reading the validation result. Our signer
reuses parsed credentials. They describe these fixtures on this machine;
large invoices, concurrency, HTTP, memory use, and other platforms were not
measured.

Fresh-process medians, including startup and one simplified-invoice operation:

| Operation | Official .NET SDK | Fatoority |
| --- | ---: | ---: |
| Hash | 120 ms | 45 ms |
| Sign | 251 ms | 53 ms |
| Validate | 1,298 ms | 185 ms |

What each library adds to a .NET 8 app that is published for Linux x64, without compression:

| | Official .NET SDK 238-R3.4.8 | Fatoority 0.8.0 |
| --- | ---: | ---: |
| Size | 105 MB | 16 MB |
| Files | 90 | 2 |

The official SDK brings a Java runtime for .NET (IKVM). Its files for other platforms are not counted.

See the [C# benchmark harness](https://github.com/mqqz/fatoority/tree/main/bench/dotnet)
for reproduction commands and the
[recorded results](https://github.com/mqqz/fatoority/blob/main/bench/dotnet/results/2026-12-25/report.md)
for raw samples, binary hashes, and measurement details.

## Java

Measured on Linux x86_64 with an AMD Ryzen 7 7800X3D, OpenJDK 11.0.25 for both
implementations, and a Rust release build on 2026-12-25. Each value is the
median milliseconds per warm call across seven batches, after warming up for at
least 15 calls and 3 seconds.

| Operation | Invoice | Official Java SDK | Fatoority | Speedup |
| --- | --- | ---: | ---: | ---: |
| Hash | Simplified | 0.460 ms | 0.180 ms | 2.6× |
| Hash | Standard | 0.725 ms | 0.358 ms | 2.0× |
| Sign | Simplified | 4.078 ms | 0.950 ms | 4.3× |
| Sign | Standard | 4.996 ms | 1.533 ms | 3.3× |
| Validate | Simplified | 112.934 ms | 1.322 ms | 85.4× |
| Validate | Standard | 103.409 ms | 1.384 ms | 74.7× |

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
| Hash | 476 ms | 153 ms |
| Sign | 589 ms | 150 ms |
| Validate | 1,158 ms | 263 ms |

See the [Java benchmark harness](https://github.com/mqqz/fatoority/tree/main/bench/java)
for reproduction commands and the
[recorded results](https://github.com/mqqz/fatoority/blob/main/bench/java/results/2026-12-25/report.md)
for raw samples, binary hashes, and measurement details.
