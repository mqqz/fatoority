---
title: ZATCA SDK Benchmarks
description: How fast fatoority hashes, signs and validates ZATCA e-invoices next to ZATCA's official .NET and Java SDKs, and how the times were measured.
---

# Benchmarks

fatoority validates an invoice in about 1.3 ms. ZATCA's official SDKs need more than 100 ms for the same invoice on the
same computer.

| Operation | fatoority | Official .NET SDK | Official Java SDK |
| --- | ---: | ---: | ---: |
| Validate | 1.3 to 1.4 ms | 266 to 279 ms (over 200×) | 103 to 113 ms (75 to 85×) |
| Sign | 0.9 to 1.5 ms | 14 to 15 ms (11 to 15×) | 4 to 5 ms (3 to 4×) |
| Hash | 0.2 to 0.4 ms | 2.5 to 2.9 ms (9 to 14×) | 0.5 to 0.7 ms (2 to 3×) |

The numbers in brackets say how many times faster fatoority is. Each value is for one call in a program that is already
running, for one simplified and one standard invoice. We measured
them on 25 December 2026, before the 0.9.0 release, with SDK `238-R3.4.8` on an AMD Ryzen 7 7800X3D with Linux.

In fatoority 0.8.0 and earlier, a validation takes about 6 ms: about 44× as fast as the official .NET SDK and 18× as fast
as the official Java SDK. Hashing and signing are nearly the same.

The numbers describe these invoices on this machine. Large invoices, many threads, HTTP, memory and other platforms were
not measured.

## C# / .NET

| Operation | Invoice | Official .NET SDK | fatoority | Speedup |
| --- | --- | ---: | ---: | ---: |
| Hash | Simplified | 2.469 ms | 0.171 ms | 14.4× |
| Hash | Standard | 2.922 ms | 0.323 ms | 9.1× |
| Sign | Simplified | 13.837 ms | 0.923 ms | 15.0× |
| Sign | Standard | 15.395 ms | 1.448 ms | 10.6× |
| Validate | Simplified | 266.381 ms | 1.273 ms | 209.3× |
| Validate | Standard | 279.267 ms | 1.353 ms | 206.4× |

The first call of a new process, with startup, for the simplified invoice:

| Operation | Official .NET SDK | fatoority |
| --- | ---: | ---: |
| Hash | 120 ms | 45 ms |
| Sign | 251 ms | 53 ms |
| Validate | 1,298 ms | 185 ms |

What each library adds to a .NET 8 app that is published for Linux x64, without compression, in December 2026:

| | Official .NET SDK 238-R3.4.8 | fatoority 0.8.0 |
| --- | ---: | ---: |
| Size | 105 MB | 16 MB |
| Files | 90 | 2 |

The official SDK brings a Java runtime for .NET (IKVM). Its files for other platforms are not counted.

## Java

| Operation | Invoice | Official Java SDK | fatoority | Speedup |
| --- | --- | ---: | ---: | ---: |
| Hash | Simplified | 0.460 ms | 0.180 ms | 2.6× |
| Hash | Standard | 0.725 ms | 0.358 ms | 2.0× |
| Sign | Simplified | 4.078 ms | 0.950 ms | 4.3× |
| Sign | Standard | 4.996 ms | 1.533 ms | 3.3× |
| Validate | Simplified | 112.934 ms | 1.322 ms | 85.4× |
| Validate | Standard | 103.409 ms | 1.384 ms | 74.7× |

The first call of a new process, with startup of the JVM, for the simplified invoice:

| Operation | Official Java SDK | fatoority |
| --- | ---: | ---: |
| Hash | 476 ms | 153 ms |
| Sign | 589 ms | 150 ms |
| Validate | 1,158 ms | 263 ms |

The official Java SDK is much faster than the official .NET SDK, which runs the same Java code through IKVM. So the
speedups are smaller here.

## Command line

The time of one command that calculates an invoice hash, with startup:

<!-- bench-table-start -->
| Command | Mean [ms] | Min [ms] | Max [ms] | Relative |
|:---|---:|---:|---:|---:|
| `ZATCA SDK` | 537.8 ± 8.6 | 522.0 | 549.1 | 187.35 ± 12.59 |
| `fatoora-cli` | 2.9 ± 0.2 | 2.4 | 3.6 | 1.00 |
<!-- bench-table-end -->

This table was recorded on 16 January 2026, when the project was at version 0.1.0. The machine and the version of the
official SDK were not recorded.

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
| C# | [`bench/dotnet`](https://github.com/mqqz/fatoority/tree/main/bench/dotnet) | [25 December 2026](https://github.com/mqqz/fatoority/blob/main/bench/dotnet/results/2026-12-25/report.md), with raw samples and binary hashes |
| Java | [`bench/java`](https://github.com/mqqz/fatoority/tree/main/bench/java) | [25 December 2026](https://github.com/mqqz/fatoority/blob/main/bench/java/results/2026-12-25/report.md), with raw samples and binary hashes |
| Command line | `bench/cli/hash_bench.sh`, which needs `hyperfine`. Set `FATOORA_CLI` to the official executable, and `FATOORITY_CLI` to ours unless you built it here. | `bench/cli/results/hash_bench.md` |
