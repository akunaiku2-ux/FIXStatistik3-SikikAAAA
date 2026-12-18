# APP-0003: Engine API contract and forward compatibility

- Status: Accepted
- Date: 2026-12-18
- Task: A-010
- Audience: APP feature implementers and PLATFORM bridge maintainers

## Context

A-010 establishes the pure Kotlin contract in `engine-api` before feature
workspaces depend on it. The native `engine-bridge` is absent and remains
PLATFORM-owned. APP therefore needs compile-time interfaces, typed JSON
models, safe error mapping, reflective loading, and local fixture tests without
claiming a native integration run.

## Decisions

1. Keep the A.7.2 gateway, session, job, and exception signatures unchanged.
   Calls remain synchronous at this boundary; feature callers must use
   background dispatchers.
2. Apply the serialization compiler plugin 2.5.0 with runtime 1.13.0 and JUnit
   4.13.2. These versions come from official documentation and metadata, not
   guesses ([Kotlin setup][kotlin-setup], [runtime metadata][maven-metadata],
   [JUnit metadata][junit-metadata]).
3. Set `ignoreUnknownKeys=true` for additive objects and fields. Keep
   `coerceInputValues=false` and special floating-point values disabled so a
   known property with the wrong type or a non-finite number is not silently
   accepted. Optional properties have explicit defaults
   ([JSON configuration][json-config]).
4. Keep additive identifiers such as error codes, dtypes, measures, profiles,
   and series kinds as strings. Use `ULong` for request/result seeds and retain
   open option, model, spatial, and statistic payloads as JSON objects.
5. Deserialize `table`, `chart`, `text`, and `model_result` blocks to typed
   models. Preserve an unknown block as `GenericBlock` with its original JSON
   object. Map an unknown chart kind to `ChartKind.GENERIC`
   ([polymorphic serializer][polymorphic]).
6. Map engine errors to `HumanError` without `details` or `technical`. Malformed
   input and blank required messages use a fixed `E_INTERNAL` fallback. Actions
   with blank identifiers or labels are omitted rather than rendered dead.
7. Return null from `EngineGatewayLoader` only for `ClassNotFoundException`.
   A present class with the wrong type, no public no-argument constructor, or a
   failing constructor throws `IllegalStateException` with the original cause.
8. Use only synthetic APP-owned fixtures and test fakes under `src/test`. These
   tests are not oracle comparisons, native calls, emulator tests, or proof of
   bridge availability.

## Consequences

- Feature tasks can consume typed envelopes while additive payloads remain
  extensible. Later tasks may add typed views without changing the wire contract.
- Generic blocks preserve information for diagnostics but do not claim that the
  older APP can render a new visualization correctly.
- The loader has no compile-time bridge dependency. A broken present bridge is
  distinguishable from an intentionally absent bridge.
- Final build and test-case evidence must come from `dev-android` with
  `workspace=product`, `variant=debug`, on the Arena implementation ref.

## Sources

- [Kotlin serialization setup and version pairing][kotlin-setup].
- [JSON configuration and unknown-key behavior][json-config].
- [Content-based polymorphic deserialization][polymorphic].
- [AGP built-in Kotlin and KGP alignment][agp-kotlin].
- [Serialization runtime Maven metadata][maven-metadata] and
  [JVM POM with Apache-2.0 license][serialization-pom].
- [JUnit Maven metadata][junit-metadata].

[kotlin-setup]: https://kotlinlang.org/docs/serialization-get-started.html
[json-config]: https://kotlinlang.org/docs/serialization-json-configuration.html
[polymorphic]: https://kotlinlang.org/api/kotlinx.serialization/kotlinx-serialization-json/kotlinx.serialization.json/-json-content-polymorphic-serializer/
[agp-kotlin]: https://developer.android.com/build/migrate-to-built-in-kotlin
[maven-metadata]: https://repo1.maven.org/maven2/org/jetbrains/kotlinx/kotlinx-serialization-json/maven-metadata.xml
[serialization-pom]: https://repo1.maven.org/maven2/org/jetbrains/kotlinx/kotlinx-serialization-json-jvm/1.13.0/kotlinx-serialization-json-jvm-1.13.0.pom
[junit-metadata]: https://repo1.maven.org/maven2/junit/junit/maven-metadata.xml
