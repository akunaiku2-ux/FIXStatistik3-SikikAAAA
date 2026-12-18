# Design reference: android/compose-samples

- Task: A-003
- Studied: 2026-12-18 (UTC)
- Source: https://github.com/android/compose-samples
- Exact revision: `924e1b5587f54f1a8b48c39aee0f30c2f503f97d`
- Revision commit date: `2026-12-04T08:33:01+00:00` (`Update Dependencies (#1747)`)

## 1. Scope and evidence limits

This was a static study of a read-only, depth-one clone at the exact revision above. The repository contains six independent Android Studio projects, not one application with one coherent dependency set. I inspected the root README/license and the following source areas:

| Sample | Directly inspected evidence | Primary lesson |
|---|---|---|
| Reply | README; app root, activity, list/detail, ViewModel, navigation, window/posture utilities, theme, shapes, typography, empty state | Window- and posture-aware navigation and list-detail layout |
| JetNews | README; app root, Navigation 3 state/navigator/scene, home/post screens, home/post/interests ViewModels, result/error types, snackbar, shapes/typography, activity, UI tests, version catalog | Saved typed navigation, adaptive scenes, unidirectional state, recoverable errors |
| Jetchat | README; Navigation 3 root/activity, conversation state/ViewModel/screen, input/focus/back handling, theme/typography, navigation/input tests, version catalog | Entry-scoped state, saved local UI state, IME/focus and back coordination |
| Jetcaster | README; modular settings/catalog, home ViewModel/screen, app state/root/activity, player layout, adaptive utilities, loading, design tokens, domain use case/fake/tests | Modular MVI-like state, supporting panes, adaptive grids, testable domain boundaries |
| JetLagged | README; activity/screen/drawer, state/ViewModel, custom time graph, heart-rate graph/data, theme/typography, previews, smoke test | Custom measurement/drawing and dense-card adaptation, with important correctness caveats |
| Jetsnack | README; app root, custom theme, vertical grid, cart ViewModel, UI tests | Custom design-system and shared-transition ideas; intentionally incomplete behavior must not be copied |

No sample was built, launched, or tested in this study. README screenshots and animated GIFs were not treated as independent visual verification. Presence of a test source file is not evidence that it passes. The depth-one clone also does not establish the last change date of each individual sample; only the repository revision above is claimed.

No reference source, palette, font, image, vector, screenshot, logo, or other asset was copied into StatForge. The notes below record architecture and design patterns for later synthesis, not approval to reuse implementation verbatim.

## 2. License and attribution

- The root `LICENSE` contains the Apache License 2.0 text. The root README attributes the repository to **Copyright 2024 The Android Open Source Project**, and inspected source headers carry AOSP copyright years ranging from 2020 through 2026.
- Every sample has an `ASSETS_LICENSE` stating that font files use the **SIL Open Font License 1.1** and other files use Apache 2.0. All six inspected notices were byte-identical (SHA-256 `04717c7762b15ad078299b8c7a954f6dc1869fe44135381603006e4e8ee3f612`). Font reuse therefore needs its own copyright/license notice and compliance review; it is not covered by simply citing the root Apache license.
- External asset provenance still needs file-specific review. For example, the Jetsnack README names Unsplash imagery and Jetcaster loads podcast artwork from RSS feeds. The blanket sample asset notice must not be treated as proof of the rights to every remotely sourced image.
- The GitHub license API returned `spdx_id: null` for this repository. That API value is not authoritative identification; the license text and file-level notices above are the evidence used here.
- StatForge's own authoritative licensing/reuse policy remains unresolved in Issue #8. Before any future code or asset reuse, preserve required AOSP copyright and Apache-2.0 notices, check OFL/font and external-image terms separately, and obtain the project-license clarification. This PR contains high-level findings only.

Attribution for this study: **Android Open Source Project, `android/compose-samples`, revision `924e1b5587f54f1a8b48c39aee0f30c2f503f97d`**. No endorsement by AOSP is implied.

## 3. Repository and version evidence

Each sample has its own `gradle/libs.versions.toml`; versions must not be blended into an assumed single baseline.

- Reply, JetNews, and Jetchat declare AGP `9.5.3`, Kotlin `2.5.0`, and Compose BOM `2026.12.00`. Reply and JetNews declare compileSdk `37`, minSdk `24`, targetSdk `33`; Jetchat declares compileSdk `37`, minSdk `24`, targetSdk `37`.
- JetNews and Jetchat declare Navigation 3 runtime/UI `1.2.2`. This is evidence of what the samples use, not by itself proof that StatForge should adopt that version.
- Jetcaster declares AGP `9.2.1`, Kotlin `2.3.21`, Compose BOM `2026.12.00`, explicit Material 3 `1.5.0`, compileSdk `37`, minSdk `24`, and targetSdk `33`.
- Jetcaster's `PillToolbar` retains an `ExperimentalMaterial3ExpressiveApi` opt-in even though ADR-0001 records `HorizontalFloatingToolbar` as stable in the officially referenced Material 3 `1.5.0` API. The sample annotation does not overturn the official API reference. A-009/A-011 must verify the actual resolved artifact and remove only redundant opt-ins proven unnecessary by compilation.
- Reply and Jetcaster use Accompanist adaptive `0.37.3` in places alongside Material 3 adaptive APIs. StatForge should prefer the officially supported Material 3 adaptive solution where it satisfies the contract, and prove the selected mixture at A-009 rather than copying all sample dependencies.

These catalogs do **not** change ADR-0001: StatForge remains pinned to AGP `9.5.3`, Gradle `9.6.0`, Kotlin `2.5.0`, Compose BOM `2026.12.00`, Material 3 `1.5.0`, minSdk `26`, compileSdk `37.1`, and targetSdk `37` until a later verified decision changes them.

## 4. Adaptive layout and navigation

### Reply: window class plus posture

- Content is single-pane for compact width, dual-pane for expanded width, and medium width is single-pane unless a non-normal fold posture is detected. The dual-pane example uses a `0.5` split and `16.dp` gap.
- Navigation independently considers width **and height**: compact width or compact height selects a navigation bar; tabletop selects a navigation bar; expanded width of at least `1200.dp` selects a permanent drawer; other cases select a rail. The permanent drawer is constrained to `200..300.dp`.
- System-bar insets and `BackHandler` are used for content and detail/drawer behavior. Previews cover several phone/tablet/desktop dimensions, but previews are not device test results.
- Static caveats: `ReplyApp.kt` references `navSuiteType`, while the only declaration found in the Reply Kotlin sources is a property of `ReplyNavSuiteScope` in another file; no declaration for that call-site reference was found. The ViewModel/detail path also calls `emails.first()` without a visible empty-list guard, stores `ex.message` as error text, and no rendering reference to the state's `loading` or `error` fields was found. These are reasons not to treat this snapshot as a build-verified or complete template.

**StatForge decision:** adopt actual-window measurement, independent navigation/content decisions, hinge avoidance, saved selection, and explicit back behavior. Do not copy the unresolved reference, raw error, or unguarded first-item access. Every state must have a safe empty/loading/error rendering path.

### JetNews: typed saved back stack and adaptive scenes

- `currentWindowAdaptiveInfo()` drives an expanded-width check. Smaller windows use a modal drawer; expanded windows show a navigation rail and lock the modal drawer closed.
- Navigation 3 keys are typed. Each top-level destination has its own back stack; the selected top-level key and initial stack use saveable/serializable state. `Navigator.goUp()` returns to the primary top-level stack when appropriate.
- A custom list-detail `SceneStrategy` activates only for expanded windows and entries carrying list/detail metadata. The home list is `334.dp` wide and supplies a detail placeholder. `rememberUpdatedState` keeps the expanded-value lambda current inside remembered entry decoration.
- The root includes shared transitions and predictive-back handling; the predictive pop example scales to `0.8` with a `0.2` pivot-fraction offset.

**StatForge decision:** the back stack should be the single source of navigation truth, with per-workspace state preservation and no independently drifting selected-tab variable. Navigation 3 `1.2.2` and the custom scene strategy are **candidates**, not yet approved dependencies; A-009/A-013 must verify API stability, process restoration, predictive back, and compatibility before selection. Four workspaces must remain predictably accessible.

### Jetcaster: supporting panes, grids, and fold-aware player

- Its supporting-pane directive allows one horizontal partition when either width or height is compact, two at expanded width with a `24.dp` spacer, and two vertical partitions in tabletop posture with a `24.dp` spacer. Default preferred pane width is `360.dp`; the hinge policy shown is `AvoidSeparating`.
- The home grid uses `GridCells.Adaptive(362.dp)`. Its followed-podcast carousel uses preferred item width `205.dp`, spacing `12.dp`, content padding `8.dp`, and item height `230.dp`.
- The player chooses two panes at expanded width or for relevant fold postures. Horizontal and vertical strategies both use `0.5` splits; tabletop uses the vertical strategy.
- The root currently shows an offline dialog instead of the app when its one-time online check is false. That is not a sufficient StatForge offline/cache/partial-result model.

**StatForge decision:** adopt supporting-pane and hinge-aware layout principles, stable list/detail selection, and adaptive grids where content benefits. Data tables may use available width; forms and prose need readable maxima. A carousel is acceptable only for genuinely browsable collections, never as an auto-advancing statistical result presentation.

### JetLagged: dense cards and custom measurement

- The home uses `FlowRow` with at most three items per row. The sleep card has a `600.dp` maximum width; compact windows place metric cards separately, while non-compact windows group pairs in `FlowColumn`.
- `TimeGraph` custom-measures an hours header, day labels, and bars. Bar width and offset derive from duration and the header width; the example scrolls horizontally and uses `50.dp`-wide hour labels.
- Preview annotations cover font scales `0.5` and `1.5`, plus phone, tablet, and foldable devices.
- Correctness caveats are significant: `numberEntries = 48` is commented as 48 half-hour blocks, but `(0..numberEntries)` is inclusive and produces 49 iterations; reverse-path code also uses hard-coded index `47`. `generateSmoothPath(listData, ...)` computes extrema from `listData` but builds grouped measurements from global `heartRateGraphData`. Visible code has no guards for empty input or a zero value range.

**StatForge decision:** reuse the *idea* of separating scale/layout calculation from drawing and testing multiple font/window configurations. Do not reuse this graph implementation. StatForge chart code needs pure, tested scale/bucket functions, explicit empty/single/constant/missing-data behavior, no global data substitution, and verified axis/label geometry.

## 5. Architecture and state

### Patterns worth carrying forward

1. **State down, events up.** JetNews separates a ViewModel-collecting wrapper from `HomeFeedScreen(uiState, callbacks...)`, allowing previews and tests to supply state directly. Jetcaster similarly exposes immutable screen state and a sealed `HomeAction`.
2. **Make impossible content states harder to represent.** JetNews uses `HomeUiState.NoPosts` versus `HasPosts`; Jetcaster uses `@Immutable` state and `ImmutableList`. StatForge should go further and keep initial loading, refreshing with content, empty, error, canceled, offline/cache, and partial results explicit rather than overloading one `NoPosts` state.
3. **Localize and consume errors.** JetNews stores an error ID plus `@StringRes`, shows one snackbar at a time with Retry, and notifies the ViewModel when it was dismissed. This is a better boundary than exposing `Throwable.message`.
4. **Keep domain logic testable.** Jetcaster separates data, domain, design system, and mobile modules. Its category use case is tested with `runTest` and a fake store. StatForge should test state reduction, request mapping, navigation, and chart calculations without an emulator; the frozen `EngineGateway` contract remains authoritative.
5. **Choose the right state owner.** ViewModel-owned screen state, saveable local UI state, and saveable navigation back stacks solve different problems. Jetchat scopes ViewModels to Navigation 3 entries with saveable-state and ViewModel-store decorators.

### Patterns not to copy

- Jetchat's `ConversationUiState` mutates a snapshot-state list and some composable callbacks call `addMessage` directly instead of sending all events through one owner. That conflicts with StatForge's immutable MVI intent/effect boundary.
- Jetcaster combines flows but also writes selection flows from inside state derivation and repeats an empty-featured selection effect in the UI. Refresh errors contain a TODO and the state can expose `throwable.message`. StatForge needs one documented state owner and human-mapped errors.
- Jetsnack intentionally fails every fifth cart increase/decrease operation, uses magenta `debugColors` to discourage Material colors, and its custom `VerticalGrid` measures all children rather than providing lazy virtualization. None is suitable for production statistics or a 100k-row grid.
- Global composition locals for navigation/shared-transition plumbing and very large screen/ViewModel files should not become StatForge's application-state mechanism.

## 6. Visual system and motion

### Observed values and useful principles

- Reply shapes are `4/8/16/24/32.dp` from extra-small through extra-large. Its theme includes normal, medium-contrast, and high-contrast light/dark schemes; contrast thresholds are approximately `0..0.33`, `0.34..0.66`, and `0.67..1.0` on supported API 34+ devices. Dynamic color is optional and disabled by default in Reply; Jetchat enables it by default on Android 12+ with branded fallback schemes.
- JetNews uses `4/4/8.dp` small/medium/large shapes, `16.dp` common content padding, `8.dp` spacing in its popular-post row, and snackbars capped at `550.dp` on large screens. Its typography distinguishes heading and paragraph line-break behavior.
- Jetcaster defines keyline `16.dp`, small shape `50%`, medium `8.dp`, and large `16.dp`. Its expressive display typography (for example `64.sp` display-large) is a media-brand treatment, not a default for dense statistical reading.
- JetLagged and Jetsnack demonstrate semantic extra-color sets through composition locals. StatForge may define theme-scoped semantic tokens for series, confidence bands, missing values, and selection, but not global mutable application state or unverified color-only encoding.
- Motion examples include JetNews list/detail fades and shared elements, Jetchat `200 ms` video fades, `250 ms` input color changes, a brief `1.03` focus scale followed by a spring, and a `600 ms` recording glow. JetLagged's custom `300.dp` drawer scales content from `1.0` to `0.8`, rounds corners from `0` to `32.dp`, and uses drag/predictive-back velocity.

### StatForge interpretation

Use restrained spatial continuity for method → request → output, stable geometry during refresh, visible focus/pressed states, and a real reduced-motion path. Keep numerical marks, axes, and tabular values stable; never use decorative motion to imply computation. New StatForge-owned color, shape, and type tokens must be synthesized in A-008 and verified for light/dark/contrast/AMOLED and font scaling. Do not copy sample palettes, Montserrat/Karla/Lato/Roboto Flex font files, gradients, or brand artwork.

## 7. Loading, empty, error, input, and recovery

- JetNews distinguishes initial full-screen loading from pull-to-refresh over existing content. With no posts and no error it offers a manual load action; errors use localized snackbar text and Retry. Its detail placeholder avoids a blank expanded pane.
- Jetchat coordinates software keyboard and extended input selectors, intercepts Back to close the selector first, uses `imePadding`/`navigationBarsPadding`, and saves selected input state. Its own README lists known input issues.
- Reply has a simple centered empty/coming-soon component, but its main list does not visibly render all ViewModel loading/error fields; it is not a complete state model to copy.
- Jetcaster provides a generic error surface with Retry and an offline dialog, but also contains raw error messages and unfinished refresh handling.

For StatForge, every workspace needs explicit loading, empty, error, offline/cache, canceled, and partial-result behavior as applicable. Loading placeholders must preserve final geometry without inventing values; refresh must not erase valid content; errors must be localized, actionable, and technically detailed only behind an authorized disclosure. Input sheets must coordinate focus, IME, insets, Back, and process restoration.

## 8. Test evidence and required StatForge matrix

Source examples inspected:

- JetNews has app navigation/post tests and a stateless `HomeFeedScreen` test that injects `NoPosts(errorMessages=...)` and asserts snackbar text. Its README describes instrumented and Robolectric execution options.
- Jetchat has navigation/back-stack regression tests and semantics-based input tests. Two tests are `@Ignore`d for keyboard synchronization/flakiness, and another contains `Thread.sleep(200)`; these are explicitly not models for StatForge's required green gates.
- Jetcaster has JVM domain tests using `runTest` and fake stores.
- JetLagged and Jetsnack inspected tests are primarily launch/navigation smoke tests. No Reply files under `src/test` or `src/androidTest` were found at this revision.

None of these tests was executed here. StatForge needs, at minimum:

- JVM tests for immutable state transitions, error mapping, saved navigation/back behavior, request validation, and chart scales/buckets (empty, one point, constant values, missing intervals, boundary sizes).
- Compose tests for all four workspaces at compact/medium/expanded sizes, list-detail selection and placeholder, Back/predictive Back, IME/focus, process recreation, error/retry, and deterministic fake-gateway progress.
- Accessibility/visual configurations for TalkBack semantics, `0.5`/`1.5` and larger font scales, dark/light, high contrast, AMOLED, keyboard focus, and no clipped text.
- Gates must not contain `@Ignore`, arbitrary sleeps, random production failures, or dead controls; unexecuted checks must not be claimed as passing. CI remains unavailable under Issue #5, so this study claims no green build or test run.

## 9. Decisions for A-008, A-009, A-013, and A-025

### Adopt as principles

1. Actual window size, height, posture, and hinge bounds—not device model or orientation alone.
2. One navigation source of truth, per-workspace saved state, explicit Back behavior, and stable list/detail selection.
3. Stateless content with immutable state and explicit events; localized, consumable errors; testable domain/chart calculations.
4. Supporting panes and adaptive grids where they improve the task, with readable limits for forms/prose.
5. Semantic theme tokens, contrast-aware fallbacks, multi-window/font previews, and restrained reduced-motion-aware transitions.

### Adapt to StatForge

- Compact: accessible bottom pill/horizontal toolbar. Medium: rail. Expanded: persistent navigation plus optional list-detail/supporting pane. All four workspaces remain discoverable.
- Navigation 3 `1.2.2`, Material 3 adaptive layouts, and Accompanist are candidates to verify at A-009/A-013, not automatic selections.
- Data grids can use dense available width with virtualization; forms/results prose retain readable maxima. Charts use tested scales, stable axes, tabular numerals, and horizontal scrolling only when justified.
- Method → running request → output may share spatial continuity, but results never auto-rotate and progress comes only from the gateway.

### Reject

Raw exception text; unguarded `first()`/empty-data assumptions; random failures; magenta debug schemes; dead TODO controls; global mutable UI state; ignored/flaky tests and arbitrary sleeps; fixed-size/non-virtualized production grids; global chart data and off-by-one bucket errors; copied fonts/images/palettes; decorative progress/glow around numerical work; and an offline dialog that hides otherwise usable cached work.

## 10. Source index

All links below pin the studied revision.

### Repository, licensing, and versions

- [Root README](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/README.md)
- [Root Apache-2.0 license text](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/LICENSE)
- [Reply asset/font notice](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/Reply/ASSETS_LICENSE)
- [JetNews asset/font notice](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/JetNews/ASSETS_LICENSE)
- [Jetchat asset/font notice](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/Jetchat/ASSETS_LICENSE)
- [Jetcaster asset/font notice](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/Jetcaster/ASSETS_LICENSE)
- [JetLagged asset/font notice](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/JetLagged/ASSETS_LICENSE)
- [Jetsnack asset/font notice](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/Jetsnack/ASSETS_LICENSE)
- [Reply version catalog](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/Reply/gradle/libs.versions.toml)
- [JetNews version catalog](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/JetNews/gradle/libs.versions.toml)
- [Jetchat version catalog](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/Jetchat/gradle/libs.versions.toml)
- [Jetcaster version catalog](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/Jetcaster/gradle/libs.versions.toml)
- [Jetcaster module settings](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/Jetcaster/settings.gradle.kts)

### Reply

- [README](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/Reply/README.md)
- [Activity and size previews](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/Reply/app/src/main/java/com/example/reply/ui/MainActivity.kt)
- [Empty/coming-soon state](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/Reply/app/src/main/java/com/example/reply/ui/EmptyComingSoon.kt)
- [App root and content-type selection](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/Reply/app/src/main/java/com/example/reply/ui/ReplyApp.kt)
- [Navigation wrapper and breakpoints](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/Reply/app/src/main/java/com/example/reply/ui/navigation/ReplyNavigationComponents.kt)
- [List/detail and insets](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/Reply/app/src/main/java/com/example/reply/ui/ReplyListContent.kt)
- [ViewModel and UI state](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/Reply/app/src/main/java/com/example/reply/ui/ReplyHomeViewModel.kt)
- [Window/posture utilities](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/Reply/app/src/main/java/com/example/reply/ui/utils/WindowStateUtils.kt)
- [Theme and contrast selection](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/Reply/app/src/main/java/com/example/reply/ui/theme/Theme.kt)
- [Shapes](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/Reply/app/src/main/java/com/example/reply/ui/theme/Shapes.kt)
- [Typography](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/Reply/app/src/main/java/com/example/reply/ui/theme/Type.kt)

### JetNews

- [README](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/JetNews/README.md)
- [App root and size-aware drawer/rail](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/JetNews/app/src/main/java/com/example/jetnews/ui/JetnewsApp.kt)
- [Navigation display and predictive back](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/JetNews/app/src/main/java/com/example/jetnews/ui/JetnewsNavDisplay.kt)
- [List-detail scene strategy](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/JetNews/app/src/main/java/com/example/jetnews/ui/navigation/ListDetailScene.kt)
- [Saved navigation state](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/JetNews/app/src/main/java/com/example/jetnews/ui/navigation/NavigationState.kt)
- [Navigator](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/JetNews/app/src/main/java/com/example/jetnews/ui/navigation/Navigator.kt)
- [Home screen, loading, refresh, and errors](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/JetNews/app/src/main/java/com/example/jetnews/ui/home/HomeScreens.kt)
- [Home ViewModel and sealed UI state](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/JetNews/app/src/main/java/com/example/jetnews/ui/home/HomeViewModel.kt)
- [Interests ViewModel](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/JetNews/app/src/main/java/com/example/jetnews/ui/interests/InterestsViewModel.kt)
- [Post ViewModel](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/JetNews/app/src/main/java/com/example/jetnews/ui/post/PostViewModel.kt)
- [Post screen and adaptive actions](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/JetNews/app/src/main/java/com/example/jetnews/ui/post/PostScreen.kt)
- [Error message model](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/JetNews/app/src/main/java/com/example/jetnews/utils/ErrorMessage.kt)
- [Shapes](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/JetNews/app/src/main/java/com/example/jetnews/ui/theme/Shape.kt)
- [Typography](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/JetNews/app/src/main/java/com/example/jetnews/ui/theme/Type.kt)
- [Large-screen snackbar](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/JetNews/app/src/main/java/com/example/jetnews/ui/components/JetnewsSnackbarHost.kt)
- [Injected error-state UI test](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/JetNews/app/src/androidTest/java/com/example/jetnews/HomeScreenTests.kt)
- [Navigation smoke tests](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/JetNews/app/src/androidTest/java/com/example/jetnews/JetnewsTests.kt)

### Jetchat

- [README](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/Jetchat/README.md)
- [Navigation 3 root and entry-scoped ViewModels](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/Jetchat/app/src/main/java/com/example/compose/jetchat/JetchatApp.kt)
- [Conversation UI state](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/Jetchat/app/src/main/java/com/example/compose/jetchat/conversation/ConversationUiState.kt)
- [Conversation ViewModel](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/Jetchat/app/src/main/java/com/example/compose/jetchat/conversation/ConversationViewModel.kt)
- [Conversation screen and insets](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/Jetchat/app/src/main/java/com/example/compose/jetchat/conversation/Conversation.kt)
- [Input, focus, Back, and motion](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/Jetchat/app/src/main/java/com/example/compose/jetchat/conversation/UserInput.kt)
- [Dynamic/fallback theme](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/Jetchat/app/src/main/java/com/example/compose/jetchat/theme/Themes.kt)
- [Typography and font declarations](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/Jetchat/app/src/main/java/com/example/compose/jetchat/theme/Typography.kt)
- [Navigation tests](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/Jetchat/app/src/androidTest/java/com/example/compose/jetchat/NavigationTest.kt)
- [Input tests, including ignored cases](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/Jetchat/app/src/androidTest/java/com/example/compose/jetchat/UserInputTest.kt)

### Jetcaster

- [README](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/Jetcaster/README.md)
- [Home ViewModel, actions, and immutable state](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/Jetcaster/mobile/src/main/java/com/example/jetcaster/ui/home/HomeViewModel.kt)
- [Home supporting pane, directive, grid, carousel, and toolbar](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/Jetcaster/mobile/src/main/java/com/example/jetcaster/ui/home/Home.kt)
- [Player adaptive layout](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/Jetcaster/mobile/src/main/java/com/example/jetcaster/ui/player/PlayerScreen.kt)
- [App root and offline dialog](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/Jetcaster/mobile/src/main/java/com/example/jetcaster/ui/JetcasterApp.kt)
- [App state and online/navigation behavior](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/Jetcaster/mobile/src/main/java/com/example/jetcaster/ui/JetcasterAppState.kt)
- [Window-size utility](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/Jetcaster/mobile/src/main/java/com/example/jetcaster/util/WindowSizeClass.kt)
- [Design-system keyline](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/Jetcaster/core/designsystem/src/main/java/com/example/jetcaster/designsystem/theme/Keylines.kt)
- [Design-system shapes](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/Jetcaster/core/designsystem/src/main/java/com/example/jetcaster/designsystem/theme/Shape.kt)
- [Design-system typography](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/Jetcaster/core/designsystem/src/main/java/com/example/jetcaster/designsystem/theme/Type.kt)
- [Category use case](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/Jetcaster/core/domain/src/main/java/com/example/jetcaster/core/domain/FilterableCategoriesUseCase.kt)
- [Fake category store](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/Jetcaster/core/data-testing/src/main/java/com/example/jetcaster/core/data/testing/repository/TestCategoryStore.kt)
- [Domain test](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/Jetcaster/core/domain/src/test/kotlin/com/example/jetcaster/core/domain/FilterableCategoriesUseCaseTest.kt)

### JetLagged and Jetsnack

- [JetLagged README](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/JetLagged/README.md)
- [JetLagged activity](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/JetLagged/app/src/main/java/com/example/jetlagged/MainActivity.kt)
- [JetLagged screen state](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/JetLagged/app/src/main/java/com/example/jetlagged/data/JetLaggedHomeScreenState.kt)
- [JetLagged ViewModel](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/JetLagged/app/src/main/java/com/example/jetlagged/data/JetLaggedHomeScreenViewModel.kt)
- [JetLagged adaptive card flow](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/JetLagged/app/src/main/java/com/example/jetlagged/JetLaggedScreen.kt)
- [JetLagged custom drawer](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/JetLagged/app/src/main/java/com/example/jetlagged/JetLaggedDrawer.kt)
- [JetLagged custom TimeGraph measurement](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/JetLagged/app/src/main/java/com/example/jetlagged/sleep/TimeGraph.kt)
- [JetLagged heart-rate path and highlight drawing](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/JetLagged/app/src/main/java/com/example/jetlagged/heartrate/HeartRateGraph.kt)
- [JetLagged bucket constants and fake data](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/JetLagged/app/src/main/java/com/example/jetlagged/data/FakeHeartRateData.kt)
- [JetLagged font/device previews](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/JetLagged/app/src/main/java/com/example/jetlagged/ui/util/MultiDevicePreview.kt)
- [JetLagged theme and semantic colors](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/JetLagged/app/src/main/java/com/example/jetlagged/ui/theme/Theme.kt)
- [JetLagged typography and font declaration](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/JetLagged/app/src/main/java/com/example/jetlagged/ui/theme/Type.kt)
- [JetLagged launch smoke test](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/JetLagged/app/src/androidTest/java/com/example/jetlagged/AppTest.kt)
- [Jetsnack README](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/Jetsnack/README.md)
- [Jetsnack app root and shared transitions](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/Jetsnack/app/src/main/java/com/example/jetsnack/ui/JetsnackApp.kt)
- [Jetsnack custom color system](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/Jetsnack/app/src/main/java/com/example/jetsnack/ui/theme/Theme.kt)
- [Jetsnack non-lazy vertical grid](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/Jetsnack/app/src/main/java/com/example/jetsnack/ui/components/Grid.kt)
- [Jetsnack intentional cart failures](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/Jetsnack/app/src/main/java/com/example/jetsnack/ui/home/cart/CartViewModel.kt)
- [Jetsnack navigation tests](https://github.com/android/compose-samples/blob/924e1b5587f54f1a8b48c39aee0f30c2f503f97d/Jetsnack/app/src/androidTest/java/com/example/jetsnack/AppTest.kt)

Next input to A-008: preserve the verified adaptive/navigation/state principles above, but define StatForge-owned tokens and components only after the remaining serial reference studies. Navigation/library selection and any code reuse remain subject to A-009 verification and Issue #8's license clarification.
