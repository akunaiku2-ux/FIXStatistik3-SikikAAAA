# Design reference: devrath/Material-3-Design-Kit

- Task: A-004
- Studied: 2026-12-18 (UTC)
- Source: https://github.com/devrath/Material-3-Design-Kit
- Exact revision: `4d26a5a84cb594b6f3150e2220e3d0a60c904251`
- Revision commit date: `2023-10-19T08:18:23Z` (`Update README.md`)

## 1. Scope and evidence limits

This was a static study of a read-only, depth-one clone of the repository's default `main` branch at the exact revision above. GitHub's commit API reported the same revision and UTC commit date. The clone contains 109 tracked files, including 25 main-source Kotlin files (2,229 lines), 34 files under `Assets/`, and two template test files.

I read the README and root license, Gradle files and wrapper properties, manifest and theme/string/color resources, **all 25 main-source Kotlin files**, and both test files. The component inventory below therefore covers the full main Kotlin source set at this revision, not only the examples highlighted in the README.

No build, emulator, preview render, screenshot comparison, or test execution was performed. README images, animated GIFs, and linked videos were not treated as independent visual or behavioral verification. The age of this snapshot matters: it demonstrates an alpha-era Material 3 catalog from 2023, not the Material 3 Expressive API baseline selected for StatForge in 2026.

No reference code, color palette, font, image, vector, screenshot, GIF, logo, or other asset was copied into StatForge.

## 2. License, provenance, and attribution

- The root `LICENSE` contains the Apache License 2.0 text (SHA-256 `c71d239df91726fc519c6eb72d318ec65820627232b2f796219e87dcf35d0ab4`), and the README says the project is Apache-2.0. Repository metadata also reports `Apache-2.0`; the separate GitHub license-content endpoint returned `spdx_id: null`. The license file itself, not that inconsistent API summary, is the primary evidence here.
- The README's license badge URL names `google/docsy`, a different project. That mismatched badge was not treated as evidence. The README's textual Apache-2.0 statement and its link to this repository's own `LICENSE` are the relevant claims.
- No copyright/license headers were found in the inspected Kotlin sources, and no separate license notice for the 34 tracked assets was found. The Apache appendix still contains its generic `[yyyy] [name of copyright owner]` placeholder; it does not identify an owner. Asset and screenshot provenance therefore must not be assumed beyond what the repository actually establishes.
- `Extensions.kt` explicitly cites Stack Overflow answer `57925521` for its reified `Context.startActivity` helper. A URL citation is not a license grant or complete attribution. The applicable third-party terms and required notices were not established in this study, so that helper must not be copied.
- StatForge's own reuse policy remains unresolved in Issue #8. Any future reuse needs file-specific provenance, preservation of applicable Apache-2.0 and third-party notices, and the project-license clarification. This PR records high-level findings only.

Attribution for this study: **devrath, `Material-3-Design-Kit`, revision `4d26a5a84cb594b6f3150e2220e3d0a60c904251`**. No endorsement by the author, Google, or Material is implied.

## 3. Historical version evidence

The sample declares the following versions; they describe this old reference only:

| Area | Declared value |
|---|---|
| AGP / Kotlin / Gradle wrapper | `8.1.0` / `1.8.10` / `8.0` |
| Java / Kotlin JVM target | 17 / 17 |
| compileSdk / targetSdk / minSdk | 34 / 34 / 24 |
| Compose compiler / Compose UI | `1.4.3` / `1.5.3` |
| Compose BOM | `2023.03.00` (the platform declaration is repeated several times) |
| Material 3 / window-size-class | `1.2.0-alpha09` / `1.2.0-alpha09` |
| Navigation Compose | `2.7.4` |
| Accompanist flow layout / Coil | `0.24.8-beta` / `2.4.0` |

These values do **not** change ADR-0001. StatForge remains pinned to JDK 17, AGP `9.5.3`, Gradle `9.6.0`, Kotlin/KGP `2.5.0`, Compose BOM `2026.12.00`, Compose `1.13.1`, Material 3 `1.5.0`, minSdk `26`, compileSdk `37.1`, and targetSdk `37`. No `MaterialExpressiveTheme`, `MotionScheme`, `LoadingIndicator`, `SplitButtonLayout`, `ButtonGroup`, or `FloatingToolbar` implementation is present in this kit. Alpha-era opt-ins and call shapes must be verified against StatForge's resolved artifacts rather than copied.

## 4. Color roles and theme behavior

### Observed structure

- `Color.kt` defines static light/dark roles for primary, secondary, tertiary, their containers and on-colors, error roles, background, surface, surfaceVariant, outline/outlineVariant, inverse roles, surfaceTint, shadow, and scrim.
- The light primary is `#B90063`, the dark primary is `#FFB1C8`, and the declared seed is `#D40072`. Two additional custom color families (`CustomColor1`, `CustomColor2`) have light/dark and container roles, but no reference to them was found outside `Color.kt`; they are not wired into `MaterialAppTheme`.
- `Theme.kt` builds `lightColorScheme` and `darkColorScheme`. With the default `dynamicColor = true`, Android 12+ selects `dynamicDarkColorScheme` or `dynamicLightColorScheme`; otherwise it selects the static dark/light scheme. Comments calling the fallback “material-2” are inaccurate: the code calls Material 3 scheme functions.
- `MaterialTheme` receives `colorScheme`, `typography`, and `content`, but no custom `shapes`. The theme also sets `statusBarColor` to `colorScheme.primary` and assigns `isAppearanceLightStatusBars = darkTheme`. StatForge must verify icon contrast and current edge-to-edge/inset behavior rather than copying that side effect.

### Arithmetic contrast check of the static palette

I calculated WCAG relative luminance from the literal sRGB values in `Color.kt` and the ratio `(L1 + 0.05) / (L2 + 0.05)`. Values below are rounded to three decimals.

| Role pair | Light ratio | Dark ratio |
|---|---:|---:|
| primary / onPrimary | 6.475:1 | 7.729:1 |
| secondary / onSecondary | 6.484:1 | 7.759:1 |
| tertiary / onTertiary | 6.482:1 | 7.747:1 |
| error / onError | 6.461:1 | 7.717:1 |
| primaryContainer / onPrimaryContainer | 13.312:1 | 7.237:1 |
| secondaryContainer / onSecondaryContainer | 13.267:1 | 7.276:1 |
| tertiaryContainer / onTertiaryContainer | 13.290:1 | 7.223:1 |
| errorContainer / onErrorContainer | 13.260:1 | 7.239:1 |
| background/onBackground and surface/onSurface | 16.731:1 | 13.291:1 |
| surfaceVariant / onSurfaceVariant | 7.223:1 | 5.509:1 |
| inverseSurface / inverseOnSurface | 11.583:1 | 13.291:1 |
| CustomColor1 / onCustomColor1 | 6.484:1 | 7.732:1 |
| CustomColor1Container / onCustomColor1Container | 13.372:1 | 7.249:1 |
| CustomColor2 / onCustomColor2 | 6.426:1 | 7.736:1 |
| CustomColor2Container / onCustomColor2Container | 13.315:1 | 7.202:1 |
| outline / surface (non-text reference) | 4.376:1 | 5.394:1 |

All listed foreground/background text pairs exceed the WCAG AA normal-text threshold of 4.5:1 **by this arithmetic alone**. This is not an accessibility certification: dynamic colors, disabled/pressed states, actual component backgrounds, icons, charts, every role combination, and rendered font sizes were not tested. The sample palette is not approved for StatForge.

**StatForge decision:** carry forward role-based thinking—especially container/on-container pairing and optional dynamic color with a deliberate fallback—not raw color constants. A-008 must define StatForge-owned semantic tokens for dynamic, academic high-contrast, light/dark, and pure-black AMOLED modes. A-011 must test actual rendered pairs and states, including statistical series, missing values, selection, and errors; numerical text also needs tabular numerals.

## 5. Typography, shape, elevation, and spacing

- The only active typography override is `bodyLarge`: `FontFamily.Default`, `FontWeight.Normal`, `16.sp` font size, `24.sp` line height, and `0.5.sp` letter spacing. Commented examples mention `titleLarge` at `22.sp`/`28.sp`/`0.sp` and `labelSmall` at `11.sp`/`16.sp`/`0.5.sp` with medium weight, but those are not active tokens.
- No custom font family, complete type scale, `fontFeatureSettings`, or `tnum` usage was found. The README's general statement that Material 3 has small/medium/large variants is not an implementation of a StatForge type scale.
- There is no custom `Shape.kt` and no `shapes` argument to `MaterialTheme`; the kit therefore demonstrates default shapes, not a concrete custom shape/morphing scale. The README links to external shape and elevation documentation but defines no local shape or elevation token values. `ElevatedButton` is a component example, not an elevation scale.
- Demo spacing is local rather than systemic: the main catalog uses `20.dp` padding and `5.dp` spacers; bottom-sheet content uses `16.dp` content padding and `25.dp` vertical row padding; the drawer has a `16.dp` top spacer; selection demos use `50.dp` padding and `10.dp` spacers; text fields use a `20.dp` spacer; the dropdown demo uses `30.dp` padding.

**StatForge decision:** A-008 must explicitly specify the full type scale, tabular-number style, shape/morphing scale, tonal/elevation levels, and a small spacing rhythm with reasons for dense statistical reading. Do not promote arbitrary demo paddings or the single `bodyLarge` override into a design system.

## 6. Component catalog: useful ideas and limits

| Area | Observed implementation | StatForge interpretation |
|---|---|---|
| Buttons | `Button`, `ElevatedButton`, `FilledTonalButton`, `OutlinedButton`, and `TextButton` show five prominence levels. Their click handlers are empty placeholders. | Use deliberate action hierarchy, but every StatForge control needs a real event, accessible label, and test. |
| Alert dialog | A remembered Boolean controls an `AlertDialog` with confirm/dismiss actions, title/text/icon, and Toast feedback. The Boolean uses `remember`, not `rememberSaveable`. | Dialog semantics and dismiss callbacks are useful references; destructive statistical actions need explicit consequences, localized text, restoration, and real state ownership. |
| Bottom app bar | `Scaffold` combines a `BottomAppBar`, three icon actions, and a FAB; content applies the scaffold padding. Actions only show Toasts. | Preserve content-inset handling and a clear primary action; do not copy placeholder actions or assume this is the required pill/`FloatingToolbar` navigation. |
| Bottom sheets | Demonstrates both `ModalBottomSheet` and `BottomSheetScaffold`, coroutine expand/hide calls, saveable open Boolean, and a four-row `LazyColumn` with `16.dp` content padding. | Saveable visibility and scrollable sheet content are useful candidates for inspectors. StatForge needs one clear owner, focus/IME/Back behavior, and tests rather than two competing sheet patterns in one screen. |
| Text fields | Filled and outlined fields demonstrate label, placeholder, leading icon, `FEET` suffix, supporting text, numeric keyboard, and digits-only filtering. The first field sets `isError = true` unconditionally; both values use plain `remember`. | The anatomical slots are useful. `isDigitsOnly()` rejects decimal points, signs, grouping separators, and exponents, so it is not a statistical parser. Error state must derive from validated input and survive recreation. |
| Exposed dropdown | A read-only `TextField`, trailing icon, `menuAnchor()`, and five `DropdownMenuItem`s control expanded/text state with `remember`. | Useful menu anchoring concept only. Recheck the alpha-era API against Material 3 `1.5.0`; add a real label, saveable selection, keyboard/TalkBack behavior, and tests. |
| Selection controls | Checkbox, tri-state checkbox, radio buttons, and switch use local mutable state and clickable rows. The tri-state parent starts `Indeterminate` while all children are false, and child changes do not recompute the parent. The switch changes its text but not the actual theme. | Derive parent state from children and keep one immutable owner. A label-only “Dark Mode” switch is not a functioning theme control. |
| Toolbar/list | `TopAppBar` uses `pinnedScrollBehavior`, `nestedScroll`, `Scaffold`, `SnackbarHost`, and a 100-row `LazyColumn`. Back/light/dark icons only show snackbars. | Scroll/inset structure is worth studying; the controls are not evidence of working navigation or theme switching. |
| Tabs/pager | `PrimaryTabRow` and `HorizontalPager` coordinate through two `LaunchedEffect`s and `animateScrollToPage`. `selectedTabIndex` uses plain `remember`. | Bidirectional tab/pager coordination is a candidate pattern, not a finished state model. Verify current APIs, restoration, accessibility, and reduced motion. |

The kit does not supply StatForge's required editorial cards, chips, statistical charts, virtualized data grid, pill/`FloatingToolbar` navigation, or complete loading/empty/error/recovery screens. Those gaps must be filled by the remaining reference studies and A-008 synthesis, not imagined from this catalog.

## 7. Navigation, adaptivity, state, and accessibility

- The manifest declares 12 activities: the main catalog plus 11 component demos. `MainActivity` launches a separate activity for each demo through the reified helper. This is not StatForge's single-activity adaptive shell.
- Bottom navigation defines `home`, `chat`, and `settings` routes. A saveable `selectedItemIndex` is updated independently of `rememberNavController()`, and clicks call `navigate(route)` without an explicit top-level back-stack policy. The `Chat` destination mistakenly declares `title = "Settings"`, duplicating the actual Settings label.
- The navigation drawer also stores a saveable selected index, but selection only changes a title and closes the drawer; it does not navigate to distinct destinations. These examples predate the stronger single-source-of-truth decision recorded in A-003.
- Although `material3-window-size-class` is declared, no `WindowSizeClass` or `currentWindowAdaptiveInfo` usage was found in main sources. Layouts are centered `Column`/`Box` demos with `fillMaxSize`; there is no verified compact/medium/expanded, list-detail, posture, or large-screen behavior.
- No ViewModel or immutable MVI state/event architecture was found. Some selection/sheet values use `rememberSaveable`, while dialog, text-field, dropdown, tab, and several list states use plain `remember` or mutable snapshot-state lists.
- Many labels are hard-coded in Kotlin. Some icons have `contentDescription`, and the manifest sets `supportsRtl="true"`, but there are no semantics/accessibility tests, explicit 48.dp target checks, font-scale tests, or contrast tests. The main catalog's centered, non-scrolling column of 11 full-width buttons also needs small-screen/font-scale verification rather than assumed compliance.
- No real loading, empty, offline, or recoverable error state was found. The always-true text-field error and placeholder Toasts are not substitutes.

**StatForge decision:** retain the useful component anatomy, but implement one adaptive navigation/back-stack source of truth, immutable state with explicit events, localized content, safe restoration, real empty/loading/error states, and measured accessibility from A-003 and the charter.

## 8. Motion evidence

The only explicit custom motion coordination found is `HorizontalPager`/`animateScrollToPage` in the tab demo, alongside default component behavior. No custom spring specification, `MotionScheme`, reduced-motion path, haptics, shared-element transition, or predictive-back implementation was found. GIFs in `Assets/` do not prove implementation quality or current API behavior.

A-008 must define restrained, reduced-motion-aware continuity for StatForge; A-011/A-013 must verify it in the actual resolved Material/Compose versions. Numerical marks, axes, tabular values, and progress must remain stable and truthful.

## 9. Test evidence and required StatForge matrix

- `ExampleUnitTest.kt` only asserts `2 + 2 == 4`.
- `ExampleInstrumentedTest.kt` only asserts the application package name.
- No component, navigation, state-restoration, accessibility, screenshot, or theme test was found. Neither template test was executed in this study, so no passing result is claimed.

StatForge later needs JVM tests for token/contrast calculations and input parsing; Compose tests for every component state, real click behavior, dialog/sheet dismissal, tab/pager synchronization, navigation restoration, and error/retry; and accessibility/visual configurations for TalkBack, keyboard focus, touch targets, large font scales, light/dark, high contrast, dynamic color, AMOLED, and compact/expanded windows. Placeholder controls, unconditional errors, and unexecuted checks must not be reported as complete.

## 10. Decisions for A-008, A-011, and A-013

### Adopt as principles

1. Semantic color roles and explicit foreground/container pairing, with dynamic color optional rather than accidental.
2. Clear button prominence, scaffold inset handling, labeled field anatomy, scrollable sheets, and saveable UI visibility where appropriate.
3. Contrast calculation as an early check, followed by rendered accessibility testing rather than treated as a certificate.

### Adapt to StatForge

- Define new StatForge-owned color, type, shape, spacing, elevation, and motion tokens in A-008; include academic contrast, dynamic fallback, AMOLED, semantic chart colors, and `tnum`.
- Rebuild components against the ADR-0001 artifacts in A-011, with immutable state, localized validation, real events, and tests.
- Use the A-003 navigation decision in A-013: one adaptive shell and one navigation source of truth, not one activity or selected index per demo.

### Reject

The 2023 dependency baseline; copied palettes/assets; the Stack Overflow-derived helper without cleared terms; separate activities per component; independent selected-index/back-stack state; duplicate hard-coded labels; digits-only statistical input; unconditional error styling; underived tri-state; label-only theme switches; Toast/placeholder controls presented as functionality; and any claim of Expressive, adaptive, accessible, or tested behavior from this snapshot.

## 11. Source index

All repository links below pin the studied revision.

### Repository, license, configuration, and resources

- [README](https://github.com/devrath/Material-3-Design-Kit/blob/4d26a5a84cb594b6f3150e2220e3d0a60c904251/README.md)
- [Apache-2.0 license text](https://github.com/devrath/Material-3-Design-Kit/blob/4d26a5a84cb594b6f3150e2220e3d0a60c904251/LICENSE)
- [Root Gradle plugins](https://github.com/devrath/Material-3-Design-Kit/blob/4d26a5a84cb594b6f3150e2220e3d0a60c904251/Application/build.gradle.kts)
- [App dependencies and SDK versions](https://github.com/devrath/Material-3-Design-Kit/blob/4d26a5a84cb594b6f3150e2220e3d0a60c904251/Application/app/build.gradle.kts)
- [Gradle wrapper properties](https://github.com/devrath/Material-3-Design-Kit/blob/4d26a5a84cb594b6f3150e2220e3d0a60c904251/Application/gradle/wrapper/gradle-wrapper.properties)
- [Manifest and activity declarations](https://github.com/devrath/Material-3-Design-Kit/blob/4d26a5a84cb594b6f3150e2220e3d0a60c904251/Application/app/src/main/AndroidManifest.xml)
- [String resources](https://github.com/devrath/Material-3-Design-Kit/blob/4d26a5a84cb594b6f3150e2220e3d0a60c904251/Application/app/src/main/res/values/strings.xml)
- [Legacy color resources](https://github.com/devrath/Material-3-Design-Kit/blob/4d26a5a84cb594b6f3150e2220e3d0a60c904251/Application/app/src/main/res/values/colors.xml)
- [XML theme](https://github.com/devrath/Material-3-Design-Kit/blob/4d26a5a84cb594b6f3150e2220e3d0a60c904251/Application/app/src/main/res/values/themes.xml)

### Theme and application root

- [Static and custom color roles](https://github.com/devrath/Material-3-Design-Kit/blob/4d26a5a84cb594b6f3150e2220e3d0a60c904251/Application/app/src/main/java/com/istudio/materialapp/ui/theme/Color.kt)
- [Dynamic/static theme selection and status-bar side effect](https://github.com/devrath/Material-3-Design-Kit/blob/4d26a5a84cb594b6f3150e2220e3d0a60c904251/Application/app/src/main/java/com/istudio/materialapp/ui/theme/Theme.kt)
- [Typography override](https://github.com/devrath/Material-3-Design-Kit/blob/4d26a5a84cb594b6f3150e2220e3d0a60c904251/Application/app/src/main/java/com/istudio/materialapp/ui/theme/Type.kt)
- [Main component catalog](https://github.com/devrath/Material-3-Design-Kit/blob/4d26a5a84cb594b6f3150e2220e3d0a60c904251/Application/app/src/main/java/com/istudio/materialapp/MainActivity.kt)
- [Stack Overflow-attributed activity helper](https://github.com/devrath/Material-3-Design-Kit/blob/4d26a5a84cb594b6f3150e2220e3d0a60c904251/Application/app/src/main/java/com/istudio/materialapp/utils/Extensions.kt)

### Component sources

- [Alert dialog](https://github.com/devrath/Material-3-Design-Kit/blob/4d26a5a84cb594b6f3150e2220e3d0a60c904251/Application/app/src/main/java/com/istudio/materialapp/modules/ui_components/ui_alertdialog/AlertDialogActivity.kt)
- [Bottom app bar](https://github.com/devrath/Material-3-Design-Kit/blob/4d26a5a84cb594b6f3150e2220e3d0a60c904251/Application/app/src/main/java/com/istudio/materialapp/modules/ui_components/ui_bottomappbar/BottomAppBarActivity.kt)
- [Modal and scaffold bottom sheets](https://github.com/devrath/Material-3-Design-Kit/blob/4d26a5a84cb594b6f3150e2220e3d0a60c904251/Application/app/src/main/java/com/istudio/materialapp/modules/ui_components/ui_bottomSheets/MaterialBottomSheetActivity.kt)
- [Button variants](https://github.com/devrath/Material-3-Design-Kit/blob/4d26a5a84cb594b6f3150e2220e3d0a60c904251/Application/app/src/main/java/com/istudio/materialapp/modules/ui_components/ui_buttons/ButtonsActivity.kt)
- [Exposed dropdown](https://github.com/devrath/Material-3-Design-Kit/blob/4d26a5a84cb594b6f3150e2220e3d0a60c904251/Application/app/src/main/java/com/istudio/materialapp/modules/ui_components/ui_exposeddropdown/ExposedDropDownActivity.kt)
- [Navigation drawer activity](https://github.com/devrath/Material-3-Design-Kit/blob/4d26a5a84cb594b6f3150e2220e3d0a60c904251/Application/app/src/main/java/com/istudio/materialapp/modules/ui_components/ui_navigationdrawer/NavigationDrawerActivity.kt)
- [Navigation drawer content](https://github.com/devrath/Material-3-Design-Kit/blob/4d26a5a84cb594b6f3150e2220e3d0a60c904251/Application/app/src/main/java/com/istudio/materialapp/modules/ui_components/ui_navigationdrawer/NavigationContent.kt)
- [Selection component host](https://github.com/devrath/Material-3-Design-Kit/blob/4d26a5a84cb594b6f3150e2220e3d0a60c904251/Application/app/src/main/java/com/istudio/materialapp/modules/ui_components/ui_selectioncomponents/SelectionComponentsActivity.kt)
- [Checkbox and tri-state example](https://github.com/devrath/Material-3-Design-Kit/blob/4d26a5a84cb594b6f3150e2220e3d0a60c904251/Application/app/src/main/java/com/istudio/materialapp/modules/ui_components/ui_selectioncomponents/widgets/CheckBoxes.kt)
- [Radio-button example](https://github.com/devrath/Material-3-Design-Kit/blob/4d26a5a84cb594b6f3150e2220e3d0a60c904251/Application/app/src/main/java/com/istudio/materialapp/modules/ui_components/ui_selectioncomponents/widgets/RadioButtonCustom.kt)
- [Switch example](https://github.com/devrath/Material-3-Design-Kit/blob/4d26a5a84cb594b6f3150e2220e3d0a60c904251/Application/app/src/main/java/com/istudio/materialapp/modules/ui_components/ui_selectioncomponents/widgets/SwitchCustom.kt)
- [Swipeable-tab activity](https://github.com/devrath/Material-3-Design-Kit/blob/4d26a5a84cb594b6f3150e2220e3d0a60c904251/Application/app/src/main/java/com/istudio/materialapp/modules/ui_components/ui_swipabletabrows/SwipableTabRowsActivity.kt)
- [Tab/pager coordination](https://github.com/devrath/Material-3-Design-Kit/blob/4d26a5a84cb594b6f3150e2220e3d0a60c904251/Application/app/src/main/java/com/istudio/materialapp/modules/ui_components/ui_swipabletabrows/TabContainer.kt)
- [Text fields](https://github.com/devrath/Material-3-Design-Kit/blob/4d26a5a84cb594b6f3150e2220e3d0a60c904251/Application/app/src/main/java/com/istudio/materialapp/modules/ui_components/ui_textfields/TextFieldsActivity.kt)
- [Toolbar, snackbar, and scrolling list](https://github.com/devrath/Material-3-Design-Kit/blob/4d26a5a84cb594b6f3150e2220e3d0a60c904251/Application/app/src/main/java/com/istudio/materialapp/modules/ui_components/ui_toolbar/MaterialToolbarActivity.kt)
- [Bottom-navigation activity](https://github.com/devrath/Material-3-Design-Kit/blob/4d26a5a84cb594b6f3150e2220e3d0a60c904251/Application/app/src/main/java/com/istudio/materialapp/modules/ui_components/ui_bottomnavbar/activity/BottomNavigationBarActivity.kt)
- [Bottom-navigation state and items](https://github.com/devrath/Material-3-Design-Kit/blob/4d26a5a84cb594b6f3150e2220e3d0a60c904251/Application/app/src/main/java/com/istudio/materialapp/modules/ui_components/ui_bottomnavbar/content/BottomNavContent.kt)
- [Bottom-navigation destination data and Chat label defect](https://github.com/devrath/Material-3-Design-Kit/blob/4d26a5a84cb594b6f3150e2220e3d0a60c904251/Application/app/src/main/java/com/istudio/materialapp/modules/ui_components/ui_bottomnavbar/data/BottomNavigationItem.kt)
- [Bottom-navigation graph](https://github.com/devrath/Material-3-Design-Kit/blob/4d26a5a84cb594b6f3150e2220e3d0a60c904251/Application/app/src/main/java/com/istudio/materialapp/modules/ui_components/ui_bottomnavbar/graph/NavigationGraph.kt)
- [Bottom-navigation destination screens](https://github.com/devrath/Material-3-Design-Kit/blob/4d26a5a84cb594b6f3150e2220e3d0a60c904251/Application/app/src/main/java/com/istudio/materialapp/modules/ui_components/ui_bottomnavbar/screens/NavScreens.kt)

### Tests

- [Template JVM test](https://github.com/devrath/Material-3-Design-Kit/blob/4d26a5a84cb594b6f3150e2220e3d0a60c904251/Application/app/src/test/java/com/istudio/materialapp/ExampleUnitTest.kt)
- [Template instrumented test](https://github.com/devrath/Material-3-Design-Kit/blob/4d26a5a84cb594b6f3150e2220e3d0a60c904251/Application/app/src/androidTest/java/com/istudio/materialapp/ExampleInstrumentedTest.kt)

Next input to A-008, after the remaining serial reference studies: preserve the verified role/component principles above, but define StatForge-owned tokens and current APIs only through the A-008 synthesis and A-009/A-011 verification. Navigation must follow A-003, and any code or asset reuse remains subject to file-specific provenance and Issue #8's license clarification.
