---
title: ZATCA SDK Benchmarks
description: How fast fatoority hashes, signs and validates ZATCA e-invoices next to ZATCA's official .NET and Java SDKs, and how the times were measured.
---

# Benchmarks

fatoority validates an invoice in about 1.2 ms. ZATCA's official SDKs need more than 100 ms for the same invoice on the
same computer.

| Operation | fatoority | Official .NET SDK | Official Java SDK |
| --- | ---: | ---: | ---: |
| Validate | 1.2 to 1.3 ms | 269 ms (over 200×) | 106 to 123 ms (88 to 95×) |
| Sign | 1.0 to 1.5 ms | 14 to 16 ms (12 to 15×) | 4 to 5 ms (3 to 4×) |
| Hash | 0.2 to 0.4 ms | 2.5 to 2.9 ms (9 to 14×) | 0.5 to 0.7 ms (2 to 3×) |

The numbers in brackets say how many times faster fatoority is. Each value is for one call in a program that is already
running, for one simplified and one standard invoice. We measured
them on 30 December 2026 with fatoority 0.9.0 and SDK `238-R3.4.8` on an AMD Ryzen 7 7800X3D with Linux.

In fatoority 0.8.0 and earlier, a validation takes about 6 ms: about 44× as fast as the official .NET SDK and 18× as fast
as the official Java SDK. Hashing and signing are nearly the same.

The numbers describe these invoices on this machine. Large invoices, many threads, HTTP, memory and other platforms were
not measured.

## C# / .NET

| Operation | Invoice | Official .NET SDK | fatoority | Speedup |
| --- | --- | ---: | ---: | ---: |
| Hash | Simplified | 2.525 ms | 0.177 ms | 14.3× |
| Hash | Standard | 2.945 ms | 0.317 ms | 9.3× |
| Sign | Simplified | 14.323 ms | 0.951 ms | 15.1× |
| Sign | Standard | 15.979 ms | 1.381 ms | 11.6× |
| Validate | Simplified | 268.560 ms | 1.239 ms | 216.8× |
| Validate | Standard | 269.249 ms | 1.177 ms | 228.8× |

The first call of a new process, with startup, for the simplified invoice:

| Operation | Official .NET SDK | fatoority |
| --- | ---: | ---: |
| Hash | 122 ms | 50 ms |
| Sign | 249 ms | 51 ms |
| Validate | 1,313 ms | 97 ms |

What each library adds to a .NET 8 app that is published for Linux x64, without compression, in December 2026:

| | Official .NET SDK 238-R3.4.8 | fatoority 0.9.0 |
| --- | ---: | ---: |
| Size | 105 MB | 17 MB |
| Files | 90 | 2 |

The official SDK brings a Java runtime for .NET (IKVM). Its files for other platforms are not counted.

## Java

| Operation | Invoice | Official Java SDK | fatoority | Speedup |
| --- | --- | ---: | ---: | ---: |
| Hash | Simplified | 0.472 ms | 0.177 ms | 2.7× |
| Hash | Standard | 0.655 ms | 0.351 ms | 1.9× |
| Sign | Simplified | 4.408 ms | 1.005 ms | 4.4× |
| Sign | Standard | 4.833 ms | 1.465 ms | 3.3× |
| Validate | Simplified | 122.532 ms | 1.296 ms | 94.6× |
| Validate | Standard | 105.520 ms | 1.200 ms | 87.9× |

The first call of a new process, with startup of the JVM, for the simplified invoice:

| Operation | Official Java SDK | fatoority |
| --- | ---: | ---: |
| Hash | 471 ms | 157 ms |
| Sign | 575 ms | 146 ms |
| Validate | 1,196 ms | 201 ms |

The official Java SDK is much faster than the official .NET SDK, which runs the same Java code through IKVM. So the
speedups are smaller here.

## Command line

The time of one command that calculates an invoice hash, with startup:

<!-- bench-table-start -->
| Command | Mean [ms] | Min [ms] | Max [ms] | Relative |
|:---|---:|---:|---:|---:|
| `ZATCA SDK` | 547.5 ± 8.3 | 538.1 | 562.1 | 401.50 ± 44.57 |
| `fatoora-cli` | 1.4 ± 0.1 | 1.1 | 2.7 | 1.00 |
<!-- bench-table-end -->

We measured this on 30 December 2026 with fatoority 0.9.0 and the Java SDK `238-R3.4.8` on OpenJDK 11 and an AMD
Ryzen 7 7800X3D with Linux.

## How we measured

Both languages:

- The times are the median of seven batches after a warm-up, in milliseconds for each call. The .NET warm-up is 15 calls,
  and the Java one at least 15 calls and 3 seconds.
- The times for a new process are the median of five processes.
- Both implementations gave the expected hashes, both signed invoices passed the official validation, and both accepted
  the same signed documents.
- We used release builds, .NET SDK 8.0.428, and OpenJDK 11.0.25 for both Java implementations.

C#:

- The timings include the cost of the public API: XML parsing, reading the credentials in the official signing method, and
  reading the validation result. Our signer reads the credentials once.
- The official SDK's external CEN and KSA rules are the same files as ours.

Java:

- The official SDK documents only its command line, so the harness calls the hashing, signing and validation classes of its
  jar directly. Its command line and the official .NET SDK use the same classes.
- Both signers read the key once.
- The official validation reads its certificate and previous hash again on every call and logs each stage, as its command line does.
- Validation passes when there are warnings but no errors, which is the rule of the official command line.

## Run them yourself

| Comparison | How to run it | Recorded results |
| --- | --- | --- |
| C# | [`bench/dotnet`](https://github.com/mqqz/fatoority/tree/main/bench/dotnet) | [30 December 2026](https://github.com/mqqz/fatoority/blob/main/bench/dotnet/results/2026-12-30/report.md), with raw samples and binary hashes |
| Java | [`bench/java`](https://github.com/mqqz/fatoority/tree/main/bench/java) | [30 December 2026](https://github.com/mqqz/fatoority/blob/main/bench/java/results/2026-12-30/report.md), with raw samples and binary hashes |
| Command line | `bench/cli/hash_bench.sh`, which needs `hyperfine`. Set `FATOORA_CLI` to the official executable, and `FATOORITY_CLI` to ours unless you built it here. | `bench/cli/results/hash_bench.md` |
