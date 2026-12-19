# Android engine bridge

This Android library adapts the generated UniFFI Kotlin API in
`rust-core/stat-ffi` to the stable `:engine-api` interfaces. Generated Kotlin
sources, native objects, temporary Cargo workspace/target data, and the
`cargo-ndk`/`uniffi-bindgen` binaries stay under the ignored module `build/`
directory. The Rust toolchain remains in rustup's managed toolchain location.

## Build behavior

When `rust-core/` exists, Gradle copies its sources into
`build/cargo/rust-core` so Cargo never writes a generated lockfile or target
output into CORE-owned paths. It installs the Rust toolchain declared by
`rust-toolchain.toml`, adds `aarch64-linux-android`, builds `stat-ffi` with
`cargo-ndk` 4.1.2 for `arm64-v8a`, verifies every `LOAD` segment in
`libstatforge.so` is aligned to at least `0x4000`, and generates Kotlin
bindings with `uniffi-bindgen --library`. AGP's variant `Sources` API wires the
Kotlin and `jniLibs` task outputs with `addGeneratedSourceDirectory`, preserving
the distinction between generated and static source folders.

The generator version is read from the exact `uniffi = "=x.y.z"` workspace
dependency and checked against `rust-core/Cargo.lock` when that file exists. If
CORE has not committed a lockfile, Gradle uses the exact manifest pin and
keeps its resolved lock under the ignored module `build/` directory, reusing it
only while the Cargo manifests and configuration are unchanged. It logs that
lockfile parity with CORE could not be verified. The Kotlin adapter and its
tests are compiled only when both `rust-core/` and `:engine-api` are included.
Rust-dependent tasks are skipped when `rust-core/` is absent, so the Android
library remains configurable without CORE.

The bridge reads `statforge.minSdk`, `statforge.compileSdk`, and
`statforge.targetSdk` from `android-app/gradle.properties`. The SDK values are
validated together; `targetSdk` is application-only and is not assigned to
this library. The Android library plugin uses the root project's
version-catalog alias. With the repository's AGP 9.5.3 configuration, the
module does not reapply `org.jetbrains.kotlin.android`. The module declares a
Maven Central AAR from UniFFI's upstream Android fixture:
`net.java.dev.jna:jna:5.18.1@aar`. Artifact resolution has not been verified
here.

## Commands

From `android-app/`:

```sh
./gradlew :engine-bridge:testDebugUnitTest
./gradlew :engine-bridge:assembleDebug
```

The build requires an Android SDK/NDK, `rustup`, and network access for the
pinned Cargo tools and Gradle dependencies. `x86_64` is not built because no
emulator workflow currently requires it.
