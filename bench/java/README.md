# Java SDK comparison

Compares the Fatoority Kotlin/Java bindings, called from Java, with the official
ZATCA Java SDK 238-R3.4.8 using the same frozen invoice fixtures. It measures
hashing, signing, and local validation, plus fresh-process latency.

The [2026-12-24 results](results/2026-12-24/report.md) include raw samples,
binary hashes, methodology, and limitations. Historical results are kept separate
from new runs.

## Run

Requirements: Linux x86_64, Rust, Python 3.11+, a JDK 17+ for Gradle
(`JAVA_HOME`), a Java 11–14 runtime for the measurements (`JAVA`, default
`java`), and a locally downloaded `zatca-einvoicing-sdk-Java-238-R3.4.8` ZIP
or extracted directory. The official SDK is not redistributed here.

From the repository root:

```sh
JAVA_HOME=/path/to/jdk17 python3 bench/java/setup.py ~/Downloads/zatca-einvoicing-sdk-Java-238-R3.4.8.zip
JAVA=/path/to/jdk11/bin/java python3 bench/java/run.py
```

Setup checks the SDK jar against the same SHA-256 pin as
`scripts/sdk_parity.py`. It copies the jar and the SDK's `Data/Schemas` and
`Data/Rules` into the ignored `dist/benchmarks/java/` directory, writes an SDK
configuration that points at the fixture certificate and predecessor hash, builds
the Rust release library, and builds the harness with the checkout's Java
bindings (a Gradle composite build of `bindings/kotlin`). Rerunning setup
validates a fresh copy before replacing the previous SDK and build outputs; an
incomplete or different SDK fails setup. Saved results are retained. No Docker
or ZATCA network calls are required.

Both scripts accept `--work-dir`; pass the same directory to each. The runner
accepts `--output-dir`, defaulting to `results/` under the work directory. Each
run replaces files in its output directory, so choose a new directory when
preserving multiple runs.

To remove the copied SDK and build outputs after saving any wanted results:

```sh
rm -rf dist/benchmarks/java
```

## Interpretation

The official SDK documents only its command-line tool, including for use from
Java applications (by spawning a process). The harness instead calls the jar's
service classes directly — `HashingGenerationServiceImpl.getInvoiceHash`,
`SigningServiceImpl.signDocument` and `ValidationProcessorImpl.run` — which are
the same code paths the CLI and the official .NET SDK use. These are internal
classes, not a documented API.

Warm timings include XML parsing and success checks, but exclude file I/O and
fixture preparation. Both sides reuse parsed key material: the official signer
receives a parsed `PrivateKey`, and Fatoority reuses an `InvoiceSigner`.
Official validation reads its configured certificate and predecessor hash from
disk and logs each stage through log4j on every call, as the CLI does; that cost
is included. Validation passes with warnings and no errors on both sides, the
same rule the official CLI applies. These are API-level comparisons, not
isolated cryptographic benchmarks.

Hashes must match frozen expectations. An untimed signing check confirms that
both signed outputs preserve those hashes and pass the official validator.
Both validators must accept the identical frozen signed fixtures. Failures stop
the run instead of becoming performance results.

Fresh-process measurements include JVM launch, fixture reads, setup, one
operation, and exit. Filesystem caches remain warm. Both run on the same JVM
with default JIT settings, sequentially, without CPU pinning. Results do not
establish large-invoice, concurrent, HTTP, memory, or other-platform
performance.
