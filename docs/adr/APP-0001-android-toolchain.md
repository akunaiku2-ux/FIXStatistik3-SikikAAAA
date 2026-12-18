# APP-0001: Android toolchain and Material 3 Expressive baseline

- Status: Accepted
- Date: 2026-12-18
- Task: A-001
- Audience: APP implementers and PLATFORM CI maintainers

## Context

StatForge needs a reproducible Android build with Material 3 Expressive, minSdk 26, current stable Android APIs, and no dependency on a local Android Studio installation. The charter requires version verification against real registries and official documentation. It also requires the root build to declare the Android library and Kotlin Android plugins with `apply false`.

The APP sandbox has no Java, Gradle, Android SDK, adb, or emulator. GitHub HTTPS push, pull requests, merge, labels, and issues work. No Actions workflow exists on `main`; the Actions administration endpoint returns HTTP 403. These limits are recorded in `docs/blockers/app.md` and Issue #5.

## Decision

Use the following baseline for A-009. Versions are pinned rather than selected dynamically.

| Component | Selected version | Verification |
|---|---|---|
| JDK | 17 | AGP 9.5 compatibility table lists JDK 17 as minimum and default. |
| Android Gradle Plugin | 9.5.3 | Google Maven POM and Gradle module metadata exist; module status is `release`; metadata `createdBy` names Gradle 9.6.0. |
| Gradle wrapper | 9.6.0 | AGP 9.5 compatibility table lists 9.6.0 as minimum and default; AGP 9.5.3 module metadata names Gradle 9.6.0 as its creating version. |
| Kotlin/KGP and Compose compiler plugin | 2.5.0 | Maven Central metadata and POMs exist for `kotlin-gradle-plugin` and the Compose plugin marker. Official built-in Kotlin documentation permits KGP 2.2.10 or higher and aligns KGP from top-level Kotlin plugins. |
| Compose BOM | 2026.12.00 | Google Maven metadata and POM exist. Official Compose setup documentation names this as the current BOM. |
| Compose runtime/UI | 1.13.1 | Mapped by the selected BOM POM. |
| Material 3 | 1.5.0 | Stable release in Google Maven and official release notes; mapped by the selected BOM. |
| Material 3 alpha (not selected) | 1.6.0-alpha03 | Latest alpha in official metadata/release notes dated 2026-12-16. Production remains on stable 1.5.0. |
| `statforge.minSdk` | 26 | Frozen charter requirement. |
| `statforge.compileSdk` | 37.1 | Official November 2026 Compose release requires compileSdk 37.1 for Compose 1.13; the selected stable BOM maps Compose 1.13.1. AGP's API table requires AGP 9.3.1 or newer for 37.1, satisfied by 9.5.3. |
| `statforge.targetSdk` | 37 | Android 17/API 37 was released on 2026-06-16 according to the official Android 17 announcement. Target and compile SDK are intentionally different. |
| SDK Build Tools | 36.0.0 or newer compatible package selected by PLATFORM | AGP 9.5 compatibility table lists 36.0.0 as minimum/default. Final package selection is verified by the A-009 build. |
| NDK for the later engine bridge | 28.2.13676358 or a compatible r29+ package | AGP 9.5 compatibility table lists NDK 28.2.13676358 as default; bridge implementation remains PLATFORM-owned. |

Gradle 9.6.0 distribution SHA-256, published on the official checksum page:

```text
bbaeb2fef8710818cf0e261201dab964c572f92b942812df0c3620d62a529a01
```

Gradle 9.6.0 wrapper JAR SHA-256:

```text
497c8c2a7e5031f6aa847f88104aa80a93532ec32ee17bdb8d1d2f67a194a9c7
```

### Kotlin plugin model under AGP 9

AGP 9 enables built-in Kotlin by default. Applying `org.jetbrains.kotlin.android` in modules would conflict with that model. The build will therefore:

1. Keep the charter-required `com.android.application`, `com.android.library`, and `org.jetbrains.kotlin.android` declarations in the root with `apply false`.
2. Apply only the appropriate Android application/library plugin in each module; Kotlin compilation comes from AGP built-in Kotlin.
3. Declare the Compose compiler and kotlinx serialization plugins at the root with `apply false`, using Kotlin 2.5.0, and apply them only in modules that need them. Official documentation states that top-level Kotlin plugins align the KGP version.
4. Treat A-009's actual Gradle configuration and `assembleDebug` as the compatibility gate. If the retained `apply false` declaration is rejected, document the failure and use the contract-amendment process rather than silently applying an incompatible plugin or disabling checks.

This preserves the frozen root-declaration requirement without opting out of built-in Kotlin or introducing the AGP 9 deprecation warning caused by `android.builtInKotlin=false`.

## Verified Material 3 Expressive APIs

| API | Status in Material 3 1.5.0 | Implementation consequence |
|---|---|---|
| `MaterialExpressiveTheme` | Stable composable added in 1.5.0; accepts color scheme, motion scheme, shapes, typography, and content. | Use as the application theme entry point. |
| `MotionScheme.expressive()` | Stable companion function added in 1.5.0. | Supply expressive motion to the theme; use standard motion for recurring utilitarian transitions where appropriate. |
| `SplitButtonLayout` | Stable composable with leading and trailing button slots. | Use for a primary action and its contextual secondary action. |
| `ButtonGroup` | Stable composable with overflow indicator and `ButtonGroupScope` content. | Use for profile selection and connected choices; provide overflow content rather than clipping items. |
| `HorizontalFloatingToolbar` and `VerticalFloatingToolbar` | Stable composables. There is no single generic `FloatingToolbar` composable in the verified reference. | Use the orientation-specific APIs for phone and large-screen navigation. |
| `LoadingIndicator` | Added in 1.5.0 but annotated `@ExperimentalMaterial3ExpressiveApi`; determinate form accepts a progress lambda. | Isolate opt-in at the component call site and pass real job progress in the 0..1 range. |

## Consequences

- A-009 can pin a coherent stable dependency set without using alpha Material 3 APIs.
- PLATFORM must install a SDK package that accepts compileSdk 37.1; simply installing integer API 37 is not assumed to be sufficient.
- Android 17's adaptive-first behavior makes resize, free-form windows, and large-screen testing release requirements rather than optional enhancements.
- No build, lint, test, emulator, or APK result is claimed by this ADR. Those require A-009 and an available verification runner.
- The latest alpha being 1.6.0-alpha03 corrects the older alpha02 context in the prompt; this does not justify adopting an alpha in production.

## Sources

All sources were read on 2026-12-18.

1. AGP 9.5 compatibility and fixes: https://developer.android.com/build/releases/agp-9-5-0-release-notes
2. AGP API-level requirements: https://developer.android.com/build/releases/about-agp#api-level-support
3. AGP 9.5.3 POM: https://maven.google.com/com/android/tools/build/gradle/9.5.3/gradle-9.5.3.pom
4. AGP 9.5.3 module metadata: https://maven.google.com/com/android/tools/build/gradle/9.5.3/gradle-9.5.3.module
5. Built-in Kotlin migration and KGP alignment: https://developer.android.com/build/migrate-to-built-in-kotlin
6. Gradle 9.6.0 release notes: https://docs.gradle.org/9.6.0/release-notes.html
7. Gradle official checksums: https://gradle.org/release-checksums/#9.6.0
8. Kotlin 2.5.0 metadata: https://repo1.maven.org/maven2/org/jetbrains/kotlin/kotlin-gradle-plugin/maven-metadata.xml
9. Compose compiler plugin metadata: https://repo1.maven.org/maven2/org/jetbrains/kotlin/plugin/compose/org.jetbrains.kotlin.plugin.compose.gradle.plugin/maven-metadata.xml
10. Compose setup and current BOM: https://developer.android.com/develop/ui/compose/setup-compose-dependencies-and-compiler
11. Compose BOM 2026.12.00 POM: https://maven.google.com/androidx/compose/compose-bom/2026.12.00/compose-bom-2026.12.00.pom
12. Compose November 2026 stable release and compileSdk requirement: https://developer.android.com/blog/posts/jetpack-compose-november-2026-release
13. Material 3 releases: https://developer.android.com/jetpack/androidx/releases/compose-material3
14. `MaterialExpressiveTheme`: https://developer.android.com/reference/kotlin/androidx/compose/material3/MaterialExpressiveTheme.composable
15. `MotionScheme`: https://developer.android.com/reference/kotlin/androidx/compose/material3/MotionScheme
16. `SplitButtonLayout`: https://developer.android.com/reference/kotlin/androidx/compose/material3/SplitButtonLayout.composable
17. `ButtonGroup`: https://developer.android.com/reference/kotlin/androidx/compose/material3/ButtonGroup.composable
18. `HorizontalFloatingToolbar`: https://developer.android.com/reference/kotlin/androidx/compose/material3/HorizontalFloatingToolbar.composable
19. `VerticalFloatingToolbar`: https://developer.android.com/reference/kotlin/androidx/compose/material3/VerticalFloatingToolbar.composable
20. `LoadingIndicator`: https://developer.android.com/reference/kotlin/androidx/compose/material3/LoadingIndicator.composable
21. Android 17 release announcement: https://developer.android.com/blog/posts/android-17-is-here
