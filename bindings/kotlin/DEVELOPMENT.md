# Developing the Kotlin / Java bindings

For installing and using the library, see the [README](README.md). Publisher
setup is documented in the
[release guide](https://docs.fatoority.com/development/releases/#maven-central-publishing).

## Build and test

Requires Rust, Python 3.11+, JDK 17 and a C toolchain. Generated sources and the
Gradle wrapper are checked in; consumers run on Java 8+. From the repo root:

```sh
python3 scripts/build_kotlin.py
bindings/kotlin/gradlew -p bindings/kotlin test -PnativeDir="$PWD/target/jvm-release"
python3 scripts/check_kotlin.py
```

The Maven repository is `bindings/kotlin/build/repository`. A local build embeds
the host native library. CI combines Linux x86-64 (glibc 2.28+), Windows x86-64
and macOS arm64 in its `kotlin-maven` artifact. Add the local repository in your
app's Gradle configuration to test an unpublished build:

```kotlin
repositories {
    maven { url = uri("/absolute/path/to/fatoority/bindings/kotlin/build/repository") }
    mavenCentral()
}
dependencies { implementation("com.fatoority:fatoority:0.8.0") }
```

For Android, install SDK 35, build-tools 35.0.0 and NDK 28.2.13676358:

```sh
rustup target add aarch64-linux-android x86_64-linux-android
python3 scripts/build_kotlin.py --android --ndk "$ANDROID_HOME/ndk/28.2.13676358"
bindings/kotlin/gradlew -p bindings/kotlin -Pandroid=true :android:connectedDebugAndroidTest
```

Use `com.fatoority:fatoority-android:0.8.0` from that repository in Android apps.
Do not add the desktop artifact alongside it. The AAR bundles both Android native
libraries and consumer shrinker rules; its Maven metadata supplies JNA's AAR and
coroutines. Native ELF segments support 16 KiB pages. Android TLS uses bundled
Mozilla/WebPKI roots, not Android user-installed CAs or app network-security
configuration. Use prepared requests with your app's HTTP client when you need
that trust policy. Blocking API calls must run off the main thread.

Windows x86-64 also requires the [Microsoft Visual C++ v14 x64 runtime](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist).
The native DLL imports `VCRUNTIME140.dll`; it is not bundled in the JAR.

## Regeneration

```sh
python3 scripts/install_kotlin_generator.py
python3 scripts/generate_kotlin.py
python3 scripts/generate_kotlin.py --check
```

The installer pins upstream Diplomat including #1295 and applies the tracked
Kotlin patch, running backend tests first. The patch fixes optional results and
frees the native write buffer on every path, including optional string
(`String?`) returns. `DIPLOMAT_TOOL_KOTLIN` overrides its
isolated tool path. Both raw bindings and the Java-friendly facade are generated;
do not edit `generated/` by hand.
