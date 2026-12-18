# StatForge design language

- Task: A-008 — design-language synthesis
- Status: decision specification for later APP implementation; Android implementation and runtime verification are pending
- Audience: APP implementers, designers, and reviewers
- Baseline: [APP-0001](../adr/APP-0001-android-toolchain.md), including Material 3 `1.5.0`; no reference dependency or alpha API replaces that baseline
- Evidence: A-002 through A-007 and the official Material 3 Expressive, Android, and WCAG references listed in Section 11

## 1. Purpose and evidence boundary

StatForge is a statistical workbench, not a storefront or a media player. The design direction is **quiet academic instrument with selective editorial expression**: petrol and ink establish orientation, warm neutral surfaces support long reading sessions, and amber is reserved for caution or a deliberate highlight. Expression belongs in workspace navigation, selection, and the Output Studio hierarchy. It does not belong in numerical marks, axes, table cells, or progress reporting.

The Output Studio reading order is fixed:

**result → interpretation → evidence/table/chart → method reference**.

A result headline may be expressive; the interpretation must say what the result means and its limits; the evidence must expose values, units, denominators, uncertainty, and source context; the reference must explain the method. A card is not a substitute for any of those layers.

This document makes design decisions, not implementation or accessibility claims:

- The six studies are static evidence. No reference application was built or run for this synthesis, and no reference test, screenshot, or comment is treated as runtime proof.
- No reference source code, assets, palettes, font files, logos, screenshots, or vectors are copied or adopted. The hex assignments below are StatForge semantic decisions, not an imported reference theme. No font is bundled by this document.
- Issue [#8](https://github.com/akunaiku2-ux/FIXStatistik3-SikikAAAA/issues/8) remains controlling for provenance, licensing, and any future reuse. This document makes **no license-compatibility conclusion**.
- Issue [#5](https://github.com/akunaiku2-ux/FIXStatistik3-SikikAAAA/issues/5) remains controlling for Android CI and device verification. No Android build, lint, test, emulator, APK, performance, or runtime accessibility result is claimed here.
- Contrast values in Section 4 are arithmetic on the listed opaque sRGB tokens. They are not an accessibility certification and do not establish rendered, dynamic, alpha-composited, or assistive-technology behavior.
- `PENDING_ANDROID` and `PENDING_RUNTIME` in the verification matrix are intentional. Later serial tasks own those checks; A-008 does not mark them complete.

### 1.1 Units are not interchangeable

All normative StatForge layout dimensions below use Android **dp**, and all normative text sizes and line heights use Android **sp**. Spring stiffness, damping, ratios, and progress fractions are dimensionless. The following reference units are evidence only:

| Evidence unit | Examples in the studies | StatForge rule |
|---|---|---|
| CSS `px` / `rem` | fixed web navigation, menu widths, radii, and container queries | Never convert them into Android dp/sp or call them StatForge breakpoints. |
| egui points and desktop toolkit units | canvas handles, rows, panels, and interaction sizes | Never use them as Android touch-target or layout measurements. |
| Rust `f32` / document units | page geometry, canvas coordinates, and layout constants | Keep them in the reference evidence; StatForge Android tokens are independently specified. |
| Screenshot pixels | image dimensions, sampled colors, and zoom readouts | Do not infer dp, sp, touch targets, rendered contrast, or device behavior from pixels. |

## 2. Synthesis decisions and traceability

| Input | Evidence carried forward | Decision for StatForge |
|---|---|---|
| [A-002 Orion-Store](references/orion-store.md) | Actual-window adaptation, stable geometry, spatial/effects separation, reduced motion, explicit recovery, and hierarchical collections. | Use actual window metrics and stable result geometry; keep expression away from dense data. Reject raw errors, decorative progress, auto-advancing results, hidden primary navigation, and portrait locking. |
| [A-003 compose-samples](references/compose-samples.md) | Immutable state/events, one saved navigation owner, localized consumable errors, supporting panes, and pure chart/layout policies. | Preserve immutable MVI and one navigation source of truth. Treat Navigation 3 and adaptive dependencies as candidates for later verification, not inherited selections. |
| [A-004 Material-3-Design-Kit](references/material-3-design-kit.md) | Semantic container/on-container pairing and component anatomy; the 2023 snapshot has no usable Expressive baseline. | Retain role pairing, but define new tokens and verify every API against ADR-0001. Reject its old dependencies, independent selected indices, placeholder controls, and digits-only statistical input. |
| [A-005 Rhythm](references/rhythm.md) | Single-owner dimensions, stable IDs, `tnum`, explicit async states, reduced-motion risks, and truthful proportional charts. | Use one token owner and stable destination/item IDs. Never clamp accessibility font scaling, distort small proportions, conflate empty/error/loading, or animate data to imply work. |
| [A-006 getartcraft.com](references/getartcraft.md) | Editorial hierarchy, explicit units/baselines/weighting/aggregation, source inspection, missing-data semantics, and stale-async protection. | Apply editorial hierarchy only where it aids reading. Show the statistical basis beside the result and protect newer requests from stale completions. Do not transfer print/desktop sizes or branding. |
| [A-007 storytold](references/storytold.md) | Role-before-value tokens, focus restoration, ground-aware contrast cautions, stable identity, explicit recovery, and reduced-motion exceptions. | Enumerate semantic foreground/ground/state pairs, restore focus, and provide instant alternatives. Do not inherit ambiguous token ownership, fixed web menus, clickable non-semantic containers, or source-unit measurements. |
| Material 3 Expressive and Android | `MaterialExpressiveTheme`, `MotionScheme.expressive()`, standard/expressive spatial and effects specs, semantic color roles, adaptive window metrics, and accessibility testing guidance. | Use the pinned stable APIs recorded in ADR-0001. `LoadingIndicator` remains isolated behind its verified experimental opt-in; orientation-specific toolbars are used instead of assuming a generic `FloatingToolbar` API. |

### 2.1 Non-negotiable product invariants

1. **Immutable MVI:** screen state is immutable; intents go to one owner; one-shot effects are not recycled as state. Composables do not mutate shared navigation or statistical state directly.
2. **One navigation truth:** one typed root back stack owns the selected destination and Back behavior. A separate selected-tab index, route list, or layout branch must not drift from it. Per-workspace state is saved by stable destination ID.
3. **Localized actionable errors:** display the appropriate localized `message_id`/`message_en` and `suggested_actions`; never expose raw `Throwable.message` as the primary error. Technical detail is behind an authorized developer-only disclosure.
4. **Truthful computation:** production values come from `EngineGateway`; no hardcoded statistical result, timer-driven progress, or decorative loader can represent computation.
5. **Pinned baseline:** JDK 17, AGP `9.5.3`, Gradle `9.6.0`, Kotlin/KGP `2.5.0`, Compose BOM `2026.12.00`, Compose `1.13.1`, Material 3 `1.5.0`, minSdk 26, compileSdk 37.1, and targetSdk 37 remain unchanged.

## 3. Token architecture

There is one conceptual owner for each token family. Later implementation may split files by module, but must not create competing values in screens. Names describe purpose before appearance.

| Namespace | StatForge tokens | Consumer and ownership rule |
|---|---|---|
| `color.*` | `primary`, `onPrimary`, `surfaceContainer*`, `errorContainer`, `missing`, `series1..6`, `focusInner/Outer` | One root theme resolver supplies Material roles and StatForge semantic extensions. Screens consume roles, not hex literals. |
| `type.*` | `result`, `section`, `body`, `metadata`, `numeric`, `code`, `kicker` | One typography owner maps semantic roles to Material roles and verified font features. |
| `shape.*` | `square`, `small`, `medium`, `large`, `sheet`, `pill` | One shape owner defines surface/control/media radii and the limited morph policy. |
| `space.*` | `xs..huge`, `gutter.*`, `content.*`, `touch.min` | One dimension owner supplies spacing, insets, readable maxima, and effective interaction bounds. |
| `elevation.*` | `level0..level4`, `surface.*` | Custom containers use named tonal/elevation pairs; Material component defaults are not arbitrarily overridden. |
| `motion.*` | `spatial.*`, `effects.*`, `utilitarian.*`, `reduced` | One motion owner maps semantic aliases to the resolved Material `MotionScheme`; screens do not invent durations or curves. |
| `component.*` | `navigation`, `editorialCard`, `chip`, `sheet`, `state`, `chart` | Component APIs expose state and events, not independent theme or navigation owners. |
| `a11y.*` | `focus`, `touch`, `announcement`, `chartSummary` | Semantics and non-visual alternatives are part of the component contract, not a later patch. |

The root resolver derives dark mode, color source, AMOLED preference, and layout direction once, then supplies both Material and StatForge extension roles. A second independent `isSystemInDarkTheme()` read inside a chart or status component is forbidden because it can disagree with the app override.

The application root uses `MaterialExpressiveTheme` with the resolved `colorScheme`, `typography`, `shapes`, and `motionScheme`. Layout direction is supplied through the appropriate Compose `CompositionLocal`, not invented as a theme parameter. Compact horizontal pill navigation may use `HorizontalFloatingToolbar`, and vertical large-screen floating actions may use `VerticalFloatingToolbar`, only after A-011/A-013 verifies the resolved call shapes. A `NavigationRail` remains a distinct component; no generic `FloatingToolbar` symbol is assumed.

## 4. Color tokens and contrast

### 4.1 Semantic roles

| Role family | Required use |
|---|---|
| `primary` / `onPrimary` | Primary action and its foreground; never pair `onPrimary` with an unrelated container. |
| `primaryContainer` / `onPrimaryContainer` | Selected navigation, selected chips, and quiet emphasis. |
| `secondary` / `secondaryContainer` and their `on*` roles | Secondary actions and supporting selection. |
| `tertiary` / `tertiaryContainer` and their `on*` roles | Limited editorial accent or informational highlight, not a second primary action. |
| `error` / `errorContainer` and their `on*` roles | Localized failure and validation states; always include text and an action, not color alone. |
| `success`, `warning`, and their container/`on*` roles | Outcome and caution semantics; do not use success green for a merely completed animation. |
| `background`, `surface`, `surfaceVariant`, `surfaceContainer*` | Canvas, reading surfaces, cards, sheets, and tonal elevation. Each ground has an enumerated foreground. |
| `onBackground`, `onSurface`, `onSurfaceVariant` | Primary, secondary, and metadata reading on the actual ground. |
| `inverseSurface` / `inverseOnSurface` | Snackbar or temporary inverse treatment with its own pair check. |
| `outline` / `outlineVariant` | Meaningful boundaries use `outline`; `outlineVariant` is only for decorative separators and is not a contrast substitute. |
| `missing`, `missingContainer`, `onMissingContainer` | Missing/not-applicable data. `onMissingContainer` is the text role; `missing` is for a mark or hatch and is never a zero value. |
| `disabledContent` / `disabledContainer` | Truly inactive controls only. The reason and an alternative action remain available in adjacent localized text/semantics. |
| `chartBackground`, `chartAxis`, `series1..6` | A dedicated statistical ground, axes, and redundantly encoded data series. |
| `focusInner`, `focusOuter` | Two-ring keyboard/switch focus indicator on every enumerated ground. |
| `surfaceTint`, `shadow`, `scrim` | Material surface tint and transient overlays; these are not text colors and require separate alpha/state review. |

### 4.2 StatForge academic palette

The default source is **Academic**. Light, Dark, and pure-black AMOLED values are explicit so that a wallpaper cannot silently change the meaning of a statistical series. These are semantic assignments for StatForge, not a copied reference palette.

| Token | Light | Dark | AMOLED |
|---|---|---|---|
| `primary` | `#00596B` | `#7CD5E5` | `#7CD5E5` |
| `onPrimary` | `#FFFFFF` | `#00363F` | `#00363F` |
| `primaryContainer` | `#C7E8EE` | `#00505F` | `#00505F` |
| `onPrimaryContainer` | `#00333D` | `#C7E8EE` | `#C7E8EE` |
| `secondary` | `#4B5563` | `#C5CBD4` | `#C5CBD4` |
| `onSecondary` | `#FFFFFF` | `#2B3138` | `#2B3138` |
| `secondaryContainer` | `#E2E4E9` | `#424A53` | `#424A53` |
| `onSecondaryContainer` | `#2E3238` | `#E1E6EE` | `#E1E6EE` |
| `tertiary` | `#7A5300` | `#F2C66D` | `#F2C66D` |
| `onTertiary` | `#FFFFFF` | `#3E2A00` | `#3E2A00` |
| `tertiaryContainer` | `#FFE0A3` | `#5C4308` | `#5C4308` |
| `onTertiaryContainer` | `#3E2A00` | `#FFE0A3` | `#FFE0A3` |
| `error` | `#A32A32` | `#FFB4AB` | `#FFB4AB` |
| `onError` | `#FFFFFF` | `#690005` | `#690005` |
| `errorContainer` | `#FFDAD6` | `#8C1D25` | `#8C1D25` |
| `onErrorContainer` | `#410007` | `#FFDAD6` | `#FFDAD6` |
| `success` | `#256B45` | `#9BD6A5` | `#9BD6A5` |
| `onSuccess` | `#FFFFFF` | `#123B26` | `#123B26` |
| `successContainer` | `#D5F0DF` | `#214F32` | `#214F32` |
| `onSuccessContainer` | `#123B26` | `#D5F0DF` | `#D5F0DF` |
| `warning` | `#7A5300` | `#F2C66D` | `#F2C66D` |
| `onWarning` | `#FFFFFF` | `#3E2A00` | `#3E2A00` |
| `warningContainer` | `#FFE0A3` | `#5C4308` | `#5C4308` |
| `onWarningContainer` | `#3E2A00` | `#FFE0A3` | `#FFE0A3` |
| `background` | `#F6F8F9` | `#101416` | `#000000` |
| `onBackground` | `#191C1E` | `#E2E8EA` | `#F2F5F6` |
| `surface` | `#F6F8F9` | `#101416` | `#000000` |
| `onSurface` | `#191C1E` | `#E2E8EA` | `#F2F5F6` |
| `surfaceVariant` | `#DDE3E6` | `#3D484C` | `#101416` |
| `onSurfaceVariant` | `#3F4A4E` | `#C4D0D4` | `#C4D0D4` |
| `surfaceContainerLowest` | `#FFFFFF` | `#0A0D0F` | `#000000` |
| `surfaceContainerLow` | `#F0F3F5` | `#181D20` | `#0A0D0F` |
| `surfaceContainer` | `#E9EEF0` | `#1E2427` | `#101416` |
| `surfaceContainerHigh` | `#E2E8EB` | `#293135` | `#181D20` |
| `surfaceContainerHighest` | `#D8E0E4` | `#343E42` | `#293135` |
| `inverseSurface` | `#2E3133` | `#E2E8EA` | `#F2F5F6` |
| `inverseOnSurface` | `#F0F1F2` | `#2E3133` | `#101416` |
| `outline` | `#5F6E73` | `#93A4AA` | `#A7B8BE` |
| `outlineVariant` | `#8A999F` | `#65767C` | `#65767C` |
| `surfaceTint` | `#00596B` | `#7CD5E5` | `#7CD5E5` |
| `shadow` | `#000000` | `#000000` | `#000000` |
| `scrim` | `#000000` | `#000000` | `#000000` |
| `missing` | `#5F6E73` | `#C4D0D4` | `#C4D0D4` |
| `missingContainer` | `#E2E8EB` | `#293135` | `#181D20` |
| `onMissingContainer` | `#3F4A4E` | `#E2E8EA` | `#F2F5F6` |
| `disabledContent` | `#4F5D63` | `#9AA8AE` | `#9AA8AE` |
| `disabledContainer` | `#E2E8EB` | `#293135` | `#181D20` |
| `chartBackground` | `#F6F8F9` | `#101416` | `#000000` |
| `chartAxis` | `#5F6E73` | `#93A4AA` | `#A7B8BE` |
| `focusInner` | `#FFFFFF` | `#00363F` | `#00363F` |
| `focusOuter` | `#00596B` | `#7CD5E5` | `#7CD5E5` |
| `series1` | `#00596B` | `#7CD5E5` | `#7CD5E5` |
| `series2` | `#4B4E9B` | `#C3C5FF` | `#C3C5FF` |
| `series3` | `#7A5300` | `#F2C66D` | `#F2C66D` |
| `series4` | `#8A3B67` | `#FFB1D4` | `#FFB1D4` |
| `series5` | `#2F6B3A` | `#9BD6A5` | `#9BD6A5` |
| `series6` | `#55616D` | `#BECBD6` | `#BECBD6` |

**Literal-value provenance check (2026-12-18):** an exact, case-insensitive six-digit hex intersection scan of the 65 unique final values against all six merged studies found only `#FFFFFF` in `getartcraft.md` and `storytold.md`. The earlier candidate Light ground `#F7F8FA`, which also appeared in Storytold evidence, is not assigned; the final ground is `#F6F8F9`. A shared neutral literal neither proves copying nor proves independence, and the absence of other overlaps is not a provenance certification. No reference palette or theme file was imported; Issue #8 remains controlling for any future reuse.

### 4.3 Color-source resolution

| Mode | Standard Material roles | StatForge data/status roles | Required resolution behavior |
|---|---|---|---|
| Academic Light / Dark / AMOLED (default) | The corresponding column above. | The corresponding column above, including chart ground and series. | Use the static token checks below, then verify the actual rendered component states in A-011/A-032. |
| Dynamic Light / Dark (opt-in, API 31+) | `dynamicLightColorScheme` / `dynamicDarkColorScheme` from the resolved pinned library. | Academic success/warning/missing/focus/chart/series extensions; the entire Output Studio chart subtree keeps explicit academic foreground and ground roles. | Enumerate the actual resolved standard-role pairs after wallpaper, contrast-level, and state changes. No dynamic ratio is assumed or invented here. |
| Dynamic + AMOLED | Dynamic dark accent/container roles with the exact neutral remap below. | Academic AMOLED data/status/chart/focus roles on their explicit grounds. | Recompute every standard and cross-family pair after the remap; a dark dynamic scheme is not automatically an AMOLED scheme. |
| Dynamic unavailable or rejected by the contrast gate | Academic Light, Dark, or AMOLED fallback according to the requested mode. | The complete corresponding academic column, not a partially mixed scheme. | Fall back without changing the user's data or navigation state; expose a localized explanation when the preference cannot be honored. |
| System high-contrast request | Resolve actual system/dynamic roles where supported; otherwise use static Academic Light/Dark/AMOLED. | Static academic data/status roles on their explicit grounds. | Record resolved values and rerun the gate. A-008 defines no separate palette named “high contrast”; A-011 must not claim one. If enhanced contrast cannot be honored, use the static academic fallback and expose the preference status locally. |

For **Dynamic + AMOLED**, the neutral remap is exact: `background`, `surface`, and `surfaceContainerLowest` are `#000000`; `surfaceContainerLow` is `#0A0D0F`; `surfaceContainer` and `surfaceVariant` are `#101416`; `surfaceContainerHigh` is `#181D20`; `surfaceContainerHighest` is `#293135`; `onBackground` and `onSurface` are `#F2F5F6`; `onSurfaceVariant` is `#C4D0D4`; `inverseSurface` is `#F2F5F6`; `inverseOnSurface` is `#101416`; `outline` is `#A7B8BE`; and `outlineVariant` is `#65767C`. `primary`, `secondary`, `tertiary`, `error`, and their Material container/`on*` roles come only from the same resolved dynamic dark scheme. `surfaceTint` follows that scheme's `primary`; `shadow` and `scrim` are `#000000`. Academic AMOLED supplies success/warning/missing/disabled/chart/focus/series extensions.

Dynamic color is therefore an optional chrome personalization, not permission to recolor statistical meaning. Every academic extension placed on a dynamic standard ground is a **cross-family pair** and must be checked on that actual ground. If any required standard or cross-family pair fails, the resolver must use the complete academic fallback for the affected mode or a separately reviewed coherent role mapping; it must not merely reduce opacity, mix additional ad hoc colors, or rely on a component default.

### 4.4 Contrast method and static baseline

For each opaque sRGB channel `c` in `0..1`, linearize with `c/12.92` when `c <= 0.04045`, otherwise `((c+0.055)/1.055)^2.4`. Relative luminance is `0.2126 R + 0.7152 G + 0.0722 B`; contrast is `(Llighter+0.05)/(Ldarker+0.05)`. Evaluate the unrounded value against the threshold; displayed ratios are rounded only for readability.

The StatForge baseline uses **4.5:1 for normal text**, **3:1 for large text**, and **3:1 for meaningful icons, boundaries, focus, axes, and graphical marks**. The table applies a stricter 7:1 internal gate to primary `onSurface`/`onBackground` reading and 4.5:1 to the listed semantic text pairs, including large text. WCAG exceptions for genuinely inactive or decorative content are not a reason to make essential labels unreadable. Alpha colors must first be composited over the actual ground; antialiasing and font rendering still require runtime inspection.

| Foreground | Ground | Gate | Light | Dark | AMOLED |
|---|---|---:|---:|---:|---:|
| `onPrimary` | `primary` | 4.5:1 | 7.951:1 | 7.819:1 | 7.819:1 |
| `onPrimaryContainer` | `primaryContainer` | 4.5:1 | 10.517:1 | 7.007:1 | 7.007:1 |
| `onSecondary` | `secondary` | 4.5:1 | 7.557:1 | 8.046:1 | 8.046:1 |
| `onSecondaryContainer` | `secondaryContainer` | 4.5:1 | 10.130:1 | 7.172:1 | 7.172:1 |
| `onTertiary` | `tertiary` | 4.5:1 | 6.852:1 | 8.512:1 | 8.512:1 |
| `onTertiaryContainer` | `tertiaryContainer` | 4.5:1 | 10.705:1 | 7.271:1 | 7.271:1 |
| `onError` | `error` | 4.5:1 | 7.156:1 | 7.717:1 | 7.717:1 |
| `onErrorContainer` | `errorContainer` | 4.5:1 | 13.236:1 | 7.012:1 | 7.012:1 |
| `onSuccess` | `success` | 4.5:1 | 6.427:1 | 7.477:1 | 7.477:1 |
| `onSuccessContainer` | `successContainer` | 4.5:1 | 10.337:1 | 7.787:1 | 7.787:1 |
| `onWarning` | `warning` | 4.5:1 | 6.852:1 | 8.512:1 | 8.512:1 |
| `onWarningContainer` | `warningContainer` | 4.5:1 | 10.705:1 | 7.271:1 | 7.271:1 |
| `onBackground` | `background` | 7:1 | 16.077:1 | 14.964:1 | 19.167:1 |
| `onSurface` | `surface` | 7:1 | 16.077:1 | 14.964:1 | 19.167:1 |
| `onSurfaceVariant` | `surfaceVariant` | 4.5:1 | 7.043:1 | 5.974:1 | 11.750:1 |
| `inverseOnSurface` | `inverseSurface` | 4.5:1 | 11.582:1 | 10.581:1 | 16.907:1 |
| `onMissingContainer` | `missingContainer` | 4.5:1 | 7.378:1 | 10.703:1 | 15.514:1 |
| `missing` | `missingContainer` | 3:1 | 4.282:1 | 8.404:1 | 10.782:1 |
| `disabledContent` | `disabledContainer` | 4.5:1 | 5.515:1 | 5.417:1 | 6.950:1 |
| `chartAxis` | `chartBackground` | 3:1 | 4.972:1 | 7.172:1 | 10.243:1 |
| `primary` | `surface` | 4.5:1 | 7.464:1 | 11.031:1 | 12.506:1 |
| `secondary` | `surface` | 4.5:1 | 7.094:1 | 11.350:1 | 12.867:1 |
| `tertiary` | `surface` | 4.5:1 | 6.432:1 | 11.532:1 | 13.074:1 |
| `error` | `surface` | 4.5:1 | 6.718:1 | 10.910:1 | 12.369:1 |
| `success` | `surface` | 4.5:1 | 6.033:1 | 11.075:1 | 12.556:1 |
| `warning` | `surface` | 4.5:1 | 6.432:1 | 11.532:1 | 13.074:1 |
| `onSurfaceVariant` | `surface` | 4.5:1 | 8.568:1 | 11.750:1 | 13.320:1 |
| `outline` | `surface` | 3:1 | 4.972:1 | 7.172:1 | 10.243:1 |
| `onSurface` | `surfaceContainerLowest` | 7:1 | 17.126:1 | 15.746:1 | 19.167:1 |
| `onSurfaceVariant` | `surfaceContainerLowest` | 4.5:1 | 9.127:1 | 12.364:1 | 13.320:1 |
| `outline` | `surfaceContainerLowest` | 3:1 | 5.297:1 | 7.547:1 | 10.243:1 |
| `onSurface` | `surfaceContainerLow` | 7:1 | 15.368:1 | 13.732:1 | 17.791:1 |
| `onSurfaceVariant` | `surfaceContainerLow` | 4.5:1 | 8.190:1 | 10.782:1 | 12.364:1 |
| `outline` | `surfaceContainerLow` | 3:1 | 4.753:1 | 6.582:1 | 9.507:1 |
| `onSurface` | `surfaceContainer` | 7:1 | 14.641:1 | 12.690:1 | 16.907:1 |
| `onSurfaceVariant` | `surfaceContainer` | 4.5:1 | 7.803:1 | 9.964:1 | 11.750:1 |
| `outline` | `surfaceContainer` | 3:1 | 4.528:1 | 6.082:1 | 9.035:1 |
| `onSurface` | `surfaceContainerHigh` | 7:1 | 13.845:1 | 10.703:1 | 15.514:1 |
| `onSurfaceVariant` | `surfaceContainerHigh` | 4.5:1 | 7.378:1 | 8.404:1 | 10.782:1 |
| `outline` | `surfaceContainerHigh` | 3:1 | 4.282:1 | 5.130:1 | 8.291:1 |
| `onSurface` | `surfaceContainerHighest` | 7:1 | 12.806:1 | 8.865:1 | 12.093:1 |
| `onSurfaceVariant` | `surfaceContainerHighest` | 4.5:1 | 6.825:1 | 6.960:1 | 8.404:1 |
| `outline` | `surfaceContainerHighest` | 3:1 | 3.961:1 | 4.249:1 | 6.462:1 |
| `series1` | `chartBackground` | 3:1 | 7.464:1 | 11.031:1 | 12.506:1 |
| `series2` | `chartBackground` | 3:1 | 6.887:1 | 11.247:1 | 12.751:1 |
| `series3` | `chartBackground` | 3:1 | 6.432:1 | 11.532:1 | 13.074:1 |
| `series4` | `chartBackground` | 3:1 | 6.793:1 | 11.019:1 | 12.492:1 |
| `series5` | `chartBackground` | 3:1 | 6.001:1 | 11.075:1 | 12.556:1 |
| `series6` | `chartBackground` | 3:1 | 5.943:1 | 11.205:1 | 12.703:1 |

The focus check is a two-ring check, not a single accent-on-canvas assumption. The inner and outer rings must contrast with each other by at least 3:1, and at least one ring must contrast by at least 3:1 with each actual adjacent ground. The specified geometry is a 2 dp inner ring, a 1 dp transparent gap, and a 2 dp outer ring; the transparent gap shows the ground and is not counted as a contrasting ring.

| Mode | Inner / outer ring | Worst best-ring vs enumerated ground | Ground |
|---|---:|---:|---|
| Light | 7.951:1 | 5.945:1 | `surfaceContainerHighest` |
| Dark | 7.819:1 | 5.354:1 | `secondaryContainer` |
| AMOLED | 7.819:1 | 5.354:1 | `secondaryContainer` |

For charts, each series/ground pair above is only one part of the check. The following off-diagonal values are deliberately exposed because similar luminance can make hues indistinguishable. They are **diagnostic, not a passing contrast matrix**. Every series has a direct label and a distinct dash/marker encoding; touching or crossing marks require a surface-colored separation/halo or another reviewed non-color separator, and the renderer must check the immediate adjacent colors. Color alone never communicates series, significance, missingness, or status.

| Series pair (diagnostic) | Light | Dark | AMOLED |
|---|---:|---:|---:|
| `series1` / `series2` | 1.084:1 | 1.020:1 | 1.020:1 |
| `series1` / `series3` | 1.160:1 | 1.045:1 | 1.045:1 |
| `series1` / `series4` | 1.099:1 | 1.001:1 | 1.001:1 |
| `series1` / `series5` | 1.244:1 | 1.004:1 | 1.004:1 |
| `series1` / `series6` | 1.256:1 | 1.016:1 | 1.016:1 |
| `series2` / `series3` | 1.071:1 | 1.025:1 | 1.025:1 |
| `series2` / `series4` | 1.014:1 | 1.021:1 | 1.021:1 |
| `series2` / `series5` | 1.148:1 | 1.016:1 | 1.016:1 |
| `series2` / `series6` | 1.159:1 | 1.004:1 | 1.004:1 |
| `series3` / `series4` | 1.056:1 | 1.047:1 | 1.047:1 |
| `series3` / `series5` | 1.072:1 | 1.041:1 | 1.041:1 |
| `series3` / `series6` | 1.082:1 | 1.029:1 | 1.029:1 |
| `series4` / `series5` | 1.132:1 | 1.005:1 | 1.005:1 |
| `series4` / `series6` | 1.143:1 | 1.017:1 | 1.017:1 |
| `series5` / `series6` | 1.010:1 | 1.012:1 | 1.012:1 |

## 5. Typography tokens

### 5.1 Font decision

Use the **Android platform default sans-serif** for reading, labels, and numerical text, and the **platform monospace** family only for Script Console/code. This is a deliberate baseline: it avoids importing a reference font, preserves Indonesian/English fallback behavior, and respects the user's font-scale setting. No variable-font axis or downloaded font is required for expression. A future StatForge-owned font may replace the family only after its license, glyph coverage, fallback, and actual `tnum` behavior are verified in A-011/A-036; that is not approved by this document.

Every statistical table, counter, axis value, estimate, confidence limit, p-value, and changing numeric readout uses `type.numeric` or `type.numericLarge` with `fontFeatureSettings = "tnum"`. A-011 must verify equal advance widths and missing-glyph behavior on the resolved font. If `tnum` is unavailable, use a verified tabular fallback rather than claiming the feature works; do not silently substitute proportional figures.

### 5.2 Type scale

| Semantic token | Material role mapping | Size / line height | Weight / tracking | Use |
|---|---|---:|---|---|
| `type.hero` | `displaySmall` | 36 sp / 44 sp | 700 / 0 sp | First-run or genuinely empty-state orientation only; never a dense result table. |
| `type.result` | `headlineMedium` | 28 sp / 36 sp | 700 / 0 sp | Dominant Output Studio result headline; maximum two lines with full text available. |
| `type.section` | `titleLarge` | 22 sp / 28 sp | 600 / 0 sp | Workspace and evidence-section headings. |
| `type.cardTitle` | `titleMedium` | 16 sp / 24 sp | 600 / 0 sp | Method, dataset, and editorial-card titles. |
| `type.body` | `bodyLarge` | 16 sp / 24 sp | 400 / 0.2 sp | Interpretation, explanations, and form help. |
| `type.bodyCompact` | `bodyMedium` | 14 sp / 20 sp | 400 / 0.1 sp | Dense but readable supporting copy. |
| `type.metadata` | `bodySmall` | 12 sp / 16 sp | 500 / 0.2 sp | Source, timestamp, units, and secondary metadata; not a tiny-print substitute. |
| `type.label` | `labelLarge` | 14 sp / 20 sp | 600 / 0.1 sp | Buttons, chips, and actionable labels. |
| `type.labelSmall` | `labelMedium` | 12 sp / 16 sp | 600 / 0.2 sp | Compact labels with room to grow; never fixed single-line chrome. |
| `type.kicker` | `labelMedium` | 12 sp / 16 sp | 700 / 0.8 sp | Short localized section kicker only; no automatic uppercase for user data or long labels. |
| `type.numeric` | `bodyMedium` plus `tnum` | 14 sp / 20 sp | 500 / 0 sp | Table cells, axes, estimates, intervals, and denominators. |
| `type.numericLarge` | `headlineSmall` plus `tnum` | 24 sp / 32 sp | 700 / 0 sp | A single dominant numerical result, with its unit and context adjacent. |
| `type.code` | `bodyMedium`, platform monospace | 14 sp / 20 sp | 400 / 0 sp | Script Console and technical code only; horizontal scrolling is explicit. |

Text containers use `wrapContentHeight` or a minimum rather than a fixed height. Line limits require an accessible full-text alternative and must not hide units, error actions, or statistical qualifications. Letter spacing is not a replacement for readable line height or localization review.

## 6. Shape, spacing, and elevation

### 6.1 Shape and morphing

| Token | Value | Application |
|---|---:|---|
| `shape.square` | 0 dp | Data grid, plot area, table cells, canvas background, and other geometry where rounding would obscure alignment. |
| `shape.small` | 8 dp | Input fields, chips, small buttons, and compact inspectors. |
| `shape.medium` | 12 dp | Standard buttons and compact cards. |
| `shape.large` | 16 dp | Editorial cards and reading panels. |
| `shape.sheet` | 28 dp | Top corners of modal sheets and large dialogs; bottom corners follow the actual container/inset policy. |
| `shape.pill` | 50% corner size | Compact workspace navigation and selected segmented controls only. |

Shape morphing is limited to a pressed/selected control, a navigation indicator, or a canvas affordance. It uses the spatial motion alias and ends at a stable geometry. Numerical marks, axes, table cells, chart labels, and progress values never morph. Reduced motion selects the final shape immediately. The values above are StatForge decisions, not a merger of conflicting radii found in the studies.

### 6.2 Spacing and size rhythm

| Token | Value | Application |
|---|---:|---|
| `space.xs` | 4 dp | Hairline-adjacent internal spacing and compact icon/text gaps. |
| `space.sm` | 8 dp | Dense cell padding, chip internal gap, and small component spacing. |
| `space.md` | 12 dp | Related-control grouping and card internal gaps. |
| `space.lg` | 16 dp | Default screen/content padding and list-section spacing. |
| `space.xl` | 24 dp | Medium-window gutters and separation between evidence blocks. |
| `space.xxl` | 32 dp | Expanded-window gutters and major section separation. |
| `space.xxxl` | 48 dp | Empty-state breathing room and large hero separation. |
| `space.huge` | 64 dp | Rare full-screen orientation spacing, never a way to hide dense content. |
| `touch.min` | 48 dp × 48 dp | Minimum **effective interactive bounds** for every actionable element. |
| `content.reading.max` | 600 dp | Prose and interpretation measure; larger windows add panes rather than endless line length. |
| `content.form.max` | 560 dp | Forms and variable-mapping content. |
| `content.output.max` | 840 dp | Output reading column before an optional supporting pane. |
| `content.data.max` | 1200 dp | Very large data workspace cap; grids may use available width below it. |
| `sheet.max` | 640 dp | Compact/medium sheet width cap; expanded inspectors may become a supporting pane. |

Compact gutters are 16 dp, medium gutters 24 dp, and expanded gutters 32 dp. Grid rows and headers have a 48 dp minimum when actionable and grow with font scale. Visual icons may be smaller than 48 dp, but their interactive bounds may not be. Any component-specific exception must be a named token with a documented reason, not a scattered literal.

### 6.3 Tonal elevation

| Level | Custom-surface elevation | Surface token(s) | Use |
|---|---:|---|---|
| `elevation.level0` | 0 dp | `surface` or `background` | Canvas, plot area, grid, and flat reading surface. |
| `elevation.level1` | 1 dp | `surfaceContainerLow` | Resting editorial card or listed item. |
| `elevation.level2` | 3 dp | `surfaceContainer` | Raised card, selected group, or persistent inspector. |
| `elevation.level3` | 6 dp | `surfaceContainerHigh` | Sheet, dialog, or floating navigation surface. |
| `elevation.level4` | 12 dp | `surfaceContainerHighest` | Temporary modal/overlay surface only. |

Material components retain their defaults; A-011 must verify the resolved defaults before any custom mapping. A StatForge custom surface may explicitly use one of these levels. Hierarchy primarily comes from tonal surface, spacing, type, and outline; shadow is supplementary. AMOLED and dark mode must retain visible boundaries through surface containers and `outline`, not through shadow alone.

## 7. Motion and haptics

### 7.1 Spring token mapping

The pinned Material library owns the numeric spring constants. A-008 maps semantic aliases to the `MotionScheme` specs recorded in ADR-0001 rather than copying CSS cubic-beziers, millisecond durations, or reference `f32` values. Custom stiffness/damping values require a separate resolved-API review; none is approved here.

| StatForge alias | Resolved Material mapping | Intended use |
|---|---|---|
| `motion.spatial.default` | `MotionScheme.expressive().defaultSpatialSpec()` | Ordinary pane, sheet, and selected-container movement. |
| `motion.spatial.fast` | `MotionScheme.expressive().fastSpatialSpec()` | Small pressed/selected controls and short direct-manipulation feedback. |
| `motion.spatial.slow` | `MotionScheme.expressive().slowSpatialSpec()` | Rare full-screen orientation transition; never numerical result revelation. |
| `motion.effects.default` | `MotionScheme.expressive().defaultEffectsSpec()` | Color/alpha changes that do not change bounds. |
| `motion.effects.fast` | `MotionScheme.expressive().fastEffectsSpec()` | Small state-color changes. |
| `motion.effects.slow` | `MotionScheme.expressive().slowEffectsSpec()` | Rare full-screen effects only. |
| `motion.utilitarian.spatial` | `MotionScheme.standard().defaultSpatialSpec()` | Recurring table, form, and workspace transitions where expressive bounce would distract. |
| `motion.utilitarian.effects` | `MotionScheme.standard().defaultEffectsSpec()` | Recurring utilitarian color/alpha changes. |
| `motion.reduced` | Immediate final value / `snap()` where the resolved API supports it | System or in-app reduced-motion mode; no decorative loop or stagger. |

Spatial specs are for position, size, rotation, and shape; effects specs are for color and alpha. Springs may be interrupted and retargeted, but logic, semantics, and hit targets use the final state immediately. Numerical marks, axes, tabular values, and progress fractions do not animate to suggest a computation that has not occurred. No result carousel auto-advances.

`LoadingIndicator` is used only at an isolated call site with the opt-in required by ADR-0001. Determinate progress accepts only real gateway progress normalized to `0..1`; unknown duration is labeled indeterminate. Essential progress may remain visible under reduced motion, but decorative morphing, shimmer, rotation, and stagger stop. The system animator/reduced-motion setting and an in-app `System / Reduced / Full` choice are observed dynamically, not captured once in a forgotten `remember`.

### 7.2 Haptics

Haptics are optional, centralized, and redundant with visible/text feedback: profile change, canvas snap, validated warning, and successful completion are allowed; continuous computation vibration is forbidden. A user setting and system haptic setting are respected. Haptics never replace TalkBack announcements, error text, focus, or a visible selected state; device behavior remains a later A-032 verification item.

## 8. Components, state, and statistical truth

### 8.1 Component contracts

| Component | Anatomy and tokens | Required behavior |
|---|---|---|
| Pill workspace navigation | `shape.pill`, `primaryContainer`/`onPrimaryContainer`, `space.sm`, `touch.min`; compact horizontal toolbar, medium/expanded rail. | Four stable destinations remain discoverable, including overflow at large font/width constraints. Selected state is semantic as well as tonal; no auto-hiding primary navigation. |
| Editorial result card | `type.kicker` → `type.result` → `type.body` interpretation → evidence → `type.metadata` reference; `shape.large`, level1/2. | Collapsible/comparable without losing values or context; not every workspace uses the same card treatment. |
| Chip / filter / guard issue | `shape.small`, `type.labelSmall`, `space.sm`, `touch.min`; selected/error/missing roles. | Real toggle/action semantics, visible selected/error state, localized fix action, keyboard activation, and no color-only meaning. |
| Button and split action | `shape.medium`, `type.label`, primary/secondary/error roles, `touch.min`. | One clear primary action; `SplitButtonLayout` is considered only after its pinned API is resolved. Busy state prevents duplicate submission but retains a real cancel path where supported. |
| Profile `ButtonGroup` | Connected `shape.medium`/`shape.pill` selection, `primaryContainer`, `space.xs` separation. | SPSS/Stata/EViews/SmartPLS/Neutral choices use stable IDs and overflow content; no clipped choices or independent selection state. |
| Modal sheet / supporting inspector | `shape.sheet`, `sheet.max`, `space.lg`, level3; compact `ModalBottomSheet`, expanded supporting pane. | Preserve dataset/selection context, coordinate IME/insets/Back, trap and restore focus appropriately, and save visibility/selection by stable ID. |
| Data table | `shape.square`, `type.numeric`, `chartAxis`/`outline`, 48 dp actionable rows, frozen header/ID column. | Virtualized/windowed data, stable keys, explicit units and missing values, locale-aware alignment, and a non-color reading path. |
| Statistical chart | Dedicated `chartBackground`, `chartAxis`, `series1..6`, `type.numeric`, direct labels and dash/marker encodings. | Pure, separately testable scales, truthful proportions, source-range/formula inspection, crosshair tooltip plus keyboard/TalkBack equivalent, and table/summary alternative. Unknown kinds use the honest generic renderer. |
| Async state component | `surfaceContainer*`, `type.section`/`type.body`, status icon plus text, `touch.min`. | Explicit loading/refreshing/empty/no-match/error/offline/cancel/partial states with a specific recovery action and polite semantics. |

### 8.2 Navigation and MVI boundaries

The four destination IDs are `data-studio`, `analyze-console`, `model-canvas`, and `output-studio`. The root back stack is the only selector; rail, pill, overflow, and deep links are different views of that same state. State restoration uses destination and item IDs, not list positions. Back priority is: close the topmost sheet/dialog, clear a transient selection, leave a detail pane, then apply the root workspace Back policy. Predictive Back and process recreation are verified later, not assumed.

Each async request carries a request/epoch ID. A late response from an older request cannot overwrite a newer dataset, selection, or result. Screen state transitions are pure and testable; effects such as navigation, snackbar display, and haptics are one-shot. Cached content may remain visible during refresh only while its timestamp and stale/offline status are explicit.

### 8.3 Async state contract

| State | Presentation | Recovery and semantics |
|---|---|---|
| Initial loading | Footprint-preserving skeleton or labeled indeterminate indicator; no invented numbers. | Announce loading politely once; provide cancel when the operation supports it. |
| Refreshing with valid content | Keep current content stable; show a small real progress/status indicator and last-updated time. | Do not blank the screen or reset scroll/selection; allow cancel/retry according to the operation. |
| Success | Show actual result, interpretation, evidence, and method reference. | Announce completion once; move focus only when the user initiated a navigation change. |
| True empty | Explain that the confirmed result set is empty and why, if known. | Offer the relevant next action: import, open a sample, choose a method, or clear a filter. |
| No match | Distinguish a filtered/search empty result from a confirmed empty dataset. | Offer Clear filter/Show all and preserve the query for editing. |
| Initial error | Localized error title/message and inline error container; no raw technical message. | Retry or the supplied `suggested_actions`; technical details only behind developer disclosure. |
| Refresh error with stale content | Preserve valid content and label its timestamp plus the refresh failure. | Retry/dismiss without destroying usable work; do not present stale values as newly computed. |
| Offline/cache | Identify offline or cache status and the cache timestamp. | Offer reconnect/retry and keep cached work accessible; never hide it behind a blocking offline dialog. |
| Canceled | Return to the last valid state and identify cancellation. | Offer Run again/Resume where valid; announce the outcome without a false success message. |
| Partial success | Show successful blocks and identify failed/unavailable blocks separately. | Retry failed blocks or inspect details; never label the whole result complete. |
| Engine unavailable | Honest “statistics engine not installed in this build” state. | Offer the supported recovery/settings action; no fake result or dead Run button. |

### 8.4 Truthful statistical presentation

- Show the estimate with its unit, sample size/denominator, missing-count policy, uncertainty interval where supplied, p-value where supplied, and method/reference. Do not infer or manufacture a missing statistic.
- Name the baseline, period, weighting, and aggregation next to the value or in its inspector. An unweighted mean is not “total growth”; Q4/Q1 is not “YoY” without a real prior-year baseline.
- Missing, not applicable, zero, negative, and infinite/undefined values are distinct. Missing values are never plotted as zero or silently removed without disclosure.
- Bar lengths and area encodings start from a truthful zero baseline unless a different baseline is explicitly labeled and justified. Do not impose a minimum segment width that changes the represented proportion; any visibility/touch treatment is separate from the data scale.
- Keep raw values available for inspection/export even when display rounding is used. Use locale-aware APA-oriented formatting and `tnum`; rounding must not hide a meaningful sign, threshold, or uncertainty.
- Charts expose source range, formula/aggregation, missing-data policy, and a textual/table alternative. Crosshair, drag, zoom, and canvas snap always have keyboard/TalkBack/non-drag equivalents.
- Unknown fields are ignored gracefully as required by the contract; unknown chart kinds use the generic renderer with an honest label. No production placeholder data or dead controls are permitted.

## 9. Adaptive layout and accessibility requirements

### 9.1 Actual windows, resizing, and posture

Use the actual Compose window container in dp, not the device model, physical screen pixels, orientation alone, or a CSS breakpoint. StatForge adopts these window tokens:

| Metric | Compact | Medium | Expanded |
|---|---|---|---|
| Width | `< 600 dp` | `600–<840 dp` | `>= 840 dp` |
| Height | `< 480 dp` | `480–<900 dp` | `>= 900 dp` |
| Default navigation | Bottom pill/horizontal toolbar with overflow | Navigation rail | Persistent rail plus optional supporting pane |
| Content | One scrolling pane; sheets for inspection | One primary pane with adaptive supporting content where useful | List-detail/supporting panes when they improve the task |

Width and height decisions are independent. A short expanded-width window must not receive a fixed-height two-pane layout that clips content. Hinge bounds and fold posture are additional inputs; controls and reading text avoid separating hinges. Free-form resizing, split screen, DeX, rotation, font changes, and posture changes preserve the current destination, selection, scroll position where feasible, and valid draft state. All four workspaces remain reachable through visible overflow rather than disappearing.

Edge-to-edge content owns `WindowInsets` once at the shell/component boundary and accounts for status, navigation, IME, and display-cutout insets. Nested scrolling panes have explicit ownership; no nested fixed-height grid traps the user.

### 9.2 Font scaling and localization

- Text uses sp and is never clamped to a reference's `0.85..1.35` range or another accessibility-suppressing limit. Test at least 0.85, 1.0, 1.3, 1.5, and 2.0 font scales, plus the largest supported device setting.
- Containers grow or scroll; labels wrap; actions move into overflow; tables use justified horizontal scrolling with frozen context rather than clipped cells. Touch bounds remain at least 48 dp and may grow.
- Indonesian and English resources use `values-in`/`values`, localized plurals, dates, numbers, and error actions. Do not hardcode English statistical labels or concatenate quantities without plural rules.
- Verify actual glyph fallback and `tnum` after font loading/fallback changes. A fallback font state is explained honestly and never represented as a successful custom-font load.

### 9.3 RTL

- Use start/end padding, margins, alignment, and logical navigation placement. Mirror rails, toolbars, sheets, prose, and directional icons only when their meaning is directional; do not mirror statistical symbols blindly.
- Dataset schema order and mathematical axis direction are data semantics, not chrome. They do not flip implicitly with `LayoutDirection`; any locale-specific axis/table-order rule must be explicit, labeled, and tested. Legends, inspectors, and reading order adapt without detaching labels from values.
- Test Arabic-style RTL layout with Indonesian/English content, long localized labels, mixed numbers/units, icon-only actions, chart crosshairs, and Back/focus behavior. Screenshot pixels from LTR references are not RTL evidence.

### 9.4 Keyboard, switch access, and TalkBack

- Use real buttons/links and semantics roles (`Button`, `Tab`, `Switch`, `Checkbox`, `RadioButton`, heading, and expanded/selected/state properties as applicable). Enter/Space activate; arrow keys move within grouped choices/grids where appropriate; Escape closes only the topmost transient layer.
- Focus order follows the visual and task order in both layout directions. The dual focus ring is always visible. Opening a sheet/dialog moves focus into it; closing restores focus to the invoking stable item, unless that item no longer exists, in which case focus moves to a logical surviving heading/action.
- Visible text supplies its own accessible name. Icon-only controls have a unique localized purpose description; decorative icons use no description. Avoid duplicate icon-plus-label announcements and generic repeated descriptions in lists.
- TalkBack traversal exposes table headers, row/column context, selected/sort state, chart summary, units, missing values, and error actions. Custom charts/canvas provide semantic summaries and non-gesture actions; a visual crosshair alone is insufficient.
- Loading, completion, cancellation, and error announcements are polite and bounded; do not announce every progress tick or move focus unexpectedly. Manual TalkBack and Switch Access testing is required in addition to automated semantics checks.

### 9.5 Effective 48 dp touch targets

`touch.min` applies to the effective interactive rectangle, not merely the visible icon or text. Icon buttons, chips, tabs, overflow actions, chart points, canvas handles, and sheet controls each measure at least **48 dp × 48 dp** in both dimensions. Adjacent targets must not overlap; a small visual mark may sit inside a larger bounds. Non-interactive badges are not made clickable to satisfy this rule, but remain readable. Measure semantics/layout bounds at every font scale and window class, including RTL and overflow, in A-032/A-035. WCAG 2.2's 24 CSS-pixel target criterion and its exceptions are a different unit and rule; they are not substituted for StatForge's 48 dp requirement.

### 9.6 Reduced motion and contrast are runtime gates

Section 7 defines the motion aliases and instant alternative; Section 4 defines the color pairs. A-032/A-035 must verify runtime animator-scale changes, the in-app motion preference, lifecycle stop/resume, dynamic color/contrast changes, alpha states, actual component grounds, and rendered text/graphic legibility. A static ratio, a `MotionScheme` name, or an accessibility scanner result alone is not certification.

## 10. Verification matrix

This matrix is the acceptance plan for later implementation tasks. **No Android row is satisfied by this document.** `STATIC_ONLY` refers only to the arithmetic/document checks explicitly identified; `PENDING_ANDROID` requires the named later task and available runner; `EXTERNAL_OPEN` remains governed by the linked Issue.

| ID | Requirement and acceptance evidence | Owner / configurations | Status |
|---|---|---|---|
| V-01 | One token owner and ADR-0001 baseline; inspect resolved dependency/API call shapes and ensure no screen-local competing theme owner. | A-009/A-011; pinned JDK/Gradle/Compose/Material artifacts. | PENDING_ANDROID |
| V-02 | Recompute every enumerated academic foreground/ground/state pair without rounding before comparison; inspect rendered normal/large text, icons, focus, disabled, error, selected, and missing states. | A-011/A-032; Light, Dark, AMOLED, alpha and component states. | STATIC_ONLY for listed opaque pairs; runtime pending |
| V-03 | Record actual resolved dynamic light/dark pairs after wallpaper and system contrast changes; fallback on any failed required pair. | A-011/A-032; API 31+ dynamic standard/medium/high contrast where supported. | PENDING_RUNTIME |
| V-04 | Verify pure-black AMOLED background/surface/chart ground and recheck all remapped containers, outlines, focus rings, and series. | A-011/A-032; Dark + AMOLED, with and without dynamic color. | PENDING_RUNTIME |
| V-05 | Font scales 0.85/1.0/1.3/1.5/2.0 and maximum supported: no clipped text, hidden action, overlapping value, or inaccessible fallback; verify `tnum` advances and glyphs. | A-011/A-032/A-035; all workspaces, tables, charts, sheets, and console. | PENDING_ANDROID |
| V-06 | RTL start/end layout, logical focus/traversal, directional icons, schema/axis policy, mixed numbers/units, and long translations. | A-013/A-032/A-035; RTL + LTR comparison at compact/expanded sizes. | PENDING_ANDROID |
| V-07 | Keyboard/switch: Tab and arrow order, Enter/Space, Escape priority, visible dual-ring focus, focus restoration, and non-drag chart/canvas actions. | A-011/A-013/A-032; external keyboard and Switch Access. | PENDING_ANDROID |
| V-08 | TalkBack names, roles, selected/expanded/sort states, unique list items, table/chart context, bounded live regions, and no duplicate/decorative announcements. | A-032/A-035; manual TalkBack plus semantics/accessibility checks. | PENDING_ANDROID |
| V-09 | Every actionable bounds measurement is at least 48 dp × 48 dp, including icon-only, chip, tab, chart point, canvas handle, overflow, RTL, and large-font cases. | A-011/A-032/A-035; semantics bounds and real touch activation. | PENDING_ANDROID |
| V-10 | System animator/reduced-motion and in-app System/Reduced/Full changes apply dynamically; decorative loops stop, essential progress remains truthful, and final state is immediate. | A-011/A-013/A-032; runtime setting changes and lifecycle resume. | PENDING_ANDROID |
| V-11 | Actual compact/medium/expanded width and height, free-form resize, split screen, rotation, insets/IME, and state continuity; all destinations remain reachable. | A-013/A-033/A-035; resizable emulator/device configurations. | PENDING_ANDROID |
| V-12 | Foldable posture/hinge and DeX: no control/text under a hinge, usable pane transitions, external keyboard, and preserved selection/draft. | A-013/A-033; foldable/DeX or documented equivalent runner. | PENDING_ANDROID |
| V-13 | Uneven-weight aggregation, zero/missing/negative/undefined baselines, proportional geometry, units/denominators, source inspection, rounding, and generic fallback produce truthful output. | A-023/A-025/A-026; pure JVM fixtures plus rendering tests. | PENDING_ANDROID |
| V-14 | Initial loading, refresh, success, true empty, no-match, initial/refresh error, offline/cache, cancel, partial success, and engine-unavailable each render and recover distinctly. | A-021/A-023/A-030/A-035; fake gateway only in test source sets. | PENDING_ANDROID |
| V-15 | Immutable reducer/events, one root navigation owner, stable-ID restoration, stale-response rejection, localized actionable errors, and no raw primary error text. | A-013/A-021/A-030/A-035; process recreation and rapid request tests. | PENDING_ANDROID |
| V-16 | Every component control performs a real action; verified Material 3 1.5.0 APIs and the isolated `LoadingIndicator` opt-in behave as documented. | A-011/A-013/A-021; component and integration tests. | PENDING_ANDROID |
| V-17 | Measure StatForge's own 100,000 × 30 grid and 5,000-point chart workloads, memory, and recomposition; do not inherit reference performance claims. | A-034; CI/device performance runner. | PENDING_ANDROID |
| V-18 | Provenance and license review for any future implementation/asset reuse; no reference code/assets or font/palette import is authorized by A-008. | A-036 and PLATFORM; Issue #8. | EXTERNAL_OPEN |
| V-19 | Android CI/build/lint/unit/UI/emulator evidence is produced by the relevant workflow, not inferred from documentation or PLATFORM-only checks. | A-009 onward and PLATFORM; Issue #5. | EXTERNAL_OPEN |

## 11. Sources

### 11.1 StatForge evidence

1. [ADR-0001 Android toolchain and Material 3 Expressive baseline](../adr/APP-0001-android-toolchain.md).
2. [A-002 Orion-Store study](references/orion-store.md), revision `2f6ad989af397c4a2e35b23c5997043a2259fe51`.
3. [A-003 compose-samples study](references/compose-samples.md), revision `924e1b5587f54f1a8b48c39aee0f30c2f503f97d`.
4. [A-004 Material-3-Design-Kit study](references/material-3-design-kit.md), revision `4d26a5a84cb594b6f3150e2220e3d0a60c904251`.
5. [A-005 Rhythm study](references/rhythm.md), revision `a5d230d5fe7dfb4b056a8158357bed826f0a84ea`.
6. [A-006 getartcraft.com study](references/getartcraft.md), with the exact DesignCraft/GridCraft revisions recorded there.
7. [A-007 storytold study](references/storytold.md), with the five exact repository revisions recorded there.
8. [Issue #5: Android CI and Actions administration](https://github.com/akunaiku2-ux/FIXStatistik3-SikikAAAA/issues/5) and [Issue #8: license/reuse clarification](https://github.com/akunaiku2-ux/FIXStatistik3-SikikAAAA/issues/8).

### 11.2 Official design and accessibility references

Read for this synthesis on 2026-12-18; these sources inform principles and verification, not copied assets or a new dependency baseline.

- [Material 3 in Compose](https://developer.android.com/develop/ui/compose/designsystems/material3) — semantic color roles, dynamic color, typography, shapes, and tonal elevation.
- [`MaterialExpressiveTheme` API](https://developer.android.com/reference/kotlin/androidx/compose/material3/MaterialExpressiveTheme.composable) and [`MotionScheme` API](https://developer.android.com/reference/kotlin/androidx/compose/material3/MotionScheme) — stable Material 3 1.5.0 theme and spatial/effects motion specs.
- [Material 3 motion physics](https://m3.material.io/styles/motion/overview/how-it-works) — expressive/standard schemes, spring behavior, and spatial versus effects tokens.
- [Material 3 typography](https://m3.material.io/styles/typography/overview), [color roles](https://m3.material.io/styles/color/roles), and [elevation](https://m3.material.io/styles/elevation/overview) — role-based type/color and restrained tonal elevation.
- [Android adaptive apps](https://developer.android.com/develop/ui/compose/layouts/adaptive/get-started-with-adaptive-apps) — actual app-window metrics, panes, posture, configuration continuity, and input beyond touch.
- [Android accessibility guidance](https://developer.android.com/guide/topics/ui/accessibility/apps), [Compose accessibility](https://developer.android.com/develop/ui/compose/accessibility), [scalable content](https://developer.android.com/develop/ui/compose/accessibility/scalable-content), and [testing](https://developer.android.com/develop/ui/compose/accessibility/testing) — 48 dp targets, descriptions, semantics, font scaling, manual TalkBack testing, and automated checks.
- [WCAG 2.2](https://www.w3.org/TR/WCAG22/) and [Understanding Contrast (Minimum)](https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum.html) — contrast thresholds, exceptions, and the requirement not to round a failing value into a pass.

## 12. Implementation handoff

A-011 owns the first real token/theme/component implementation and its tests; A-013 owns adaptive navigation and continuity; A-023/A-025/A-026 own statistical output and chart truth; A-032/A-033/A-035 own accessibility, large-screen, and end-to-end evidence. This handoff does not activate those tasks or claim their results. Until their evidence exists, the correct status is **specified, not implemented or certified**.
