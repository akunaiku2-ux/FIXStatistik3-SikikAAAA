# Design reference: Orion Store

- Task: A-002
- Study date: 2026-12-18
- Source: https://github.com/RookieEnough/Orion-Store
- Studied revision: `2f6ad989af397c4a2e35b23c5997043a2259fe51` (`main`, commit dated 2026-12-16)
- Method: shallow read-only clone outside the StatForge repository; README, architecture guide, license, and native Compose UI source inspected. No reference code or asset was copied into StatForge.

## 1. Scope and evidence limits

Orion Store 2.0 is a single-activity Kotlin/Jetpack Compose application described by its authors as MVVM with Material 3 Expressive. Its native UI is under `app/src/main/java/com/orion/store/ui/`; `Orion Legacy/` is the older React/Capacitor implementation and was not used as the primary design source.

Files inspected directly:

- `README.md`: product structure, feature atlas, screenshots index, native/legacy boundary, and credits.
- `ARCHITECTURE.md`: stack, screen map, design-system conventions, and documented checks.
- `ui/Theme.kt`, `ui/Palettes.kt`: color, typography, dark variants, and motion scheme.
- `ui/Root.kt`, `ui/Common.kt`: window classes, navigation, shared elements, press/reveal motion, sheets, grouped components, and empty states.
- `ui/StoreScreen.kt`, `ui/Detail.kt`: catalog hierarchy, loading geometry, cards, filters, and adaptive detail layout.
- `ui/Gate.kt`, `ui/Sheets.kt`, `ui/MainViewModel.kt`: progress/error examples, cached fallback, snackbars, and haptics.
- `OrionActivity.kt`: edge-to-edge, splash, orientation, and window behavior.
- `LICENSE`: license text and the example copyright notice naming RookieZ.

This was a static source study, not a running-app evaluation. The reference was not built and its screenshots were not treated as independently verified visual evidence. Exact values below describe this revision, not a promise that StatForge will reuse them unchanged.

## 2. License and attribution

The reference root `LICENSE` identifies **GNU General Public License version 3 (GPL-3.0)**. Its example notice names **Copyright (C) 2024-2026 RookieZ**. The README credits **RookieEnough / RookieZ** and separately credits other projects; those third-party notices do not relicense Orion's own code or bundled assets.

At the studied StatForge `main` revision, the root `LICENSE` also contains GPL version 3 text, although the APP charter records a planned Apache-2.0 decision “unless a license already exists in the repo.” The two license files are not byte-identical. APP must not alter the root license or decide the project's licensing policy. The discrepancy and the charter's separate prohibition on GPL libraries in the APK require PLATFORM clarification before any reference implementation is reused.

**Attribution for this study:** design research informed by [Orion Store](https://github.com/RookieEnough/Orion-Store), by RookieEnough/RookieZ, revision `2f6ad989af397c4a2e35b23c5997043a2259fe51`, licensed GPL-3.0. This document records high-level patterns and observations only. No Kotlin source, generated palette, Material Symbols vector, Google Sans Flex font, screenshot, logo, sound, or other asset is adopted. Any future verbatim or derivative reuse requires a fresh file-level license check, preserved notices/attribution, compliance with the applicable license, and PLATFORM approval against the APK dependency policy.

## 3. Theme, color, typography, and shape

### Theme: observed system

- `OrionTheme` wraps content in `MaterialExpressiveTheme` and normally supplies `MotionScheme.expressive()`.
- Color supports light, dark, dusk, and OLED variants. Dynamic Material You color is gated to API 31+, with fixed generated tonal palettes as the alternative. OLED moves the principal surfaces to black rather than merely darkening text.
- A palette maker exposes seed/style choices and previews tones across light, dusk, dark, and OLED. This demonstrates that theme preview should use the real component tree, not an isolated color swatch alone.
- Typography includes standard and emphasized M3 roles. Emphasized roles are concentrated in headlines, selected states, and primary actions instead of being applied indiscriminately.
- The implementation bundles Google Sans Flex and also supports downloaded/custom fonts. Font scale is clamped to `0.80..1.35`; those fonts and download behavior are **not** adopted because their separate licenses and runtime cost were not established.
- The architecture guide names an M3 corner scale of 4, 8, 12, 16, 20, 28, and full rounding. Abstract `MaterialShapes` polygons are reserved for icons, avatars, and hero art rather than every data container.

### Theme: StatForge interpretation

Use dynamic color with an independently designed academic fallback, test every foreground/background pair for WCAG AA, and provide a true black AMOLED option. Keep numerical body text in a highly legible face and apply tabular figures (`tnum`) to every statistical table; Orion does not establish StatForge's numeric typography requirement. Reserve expressive shapes and emphasized type for orientation and primary actions, not dense cells, axis labels, or every card.

## 4. Components and information hierarchy

| Observed pattern | Concrete evidence in this revision | Relevance to StatForge |
|---|---|---|
| Icon-first tile and list row | `AppTile` keeps one or two title lines to stabilize lane height; `AppRow` combines leading icon, supporting text, and trailing state. | Method cards and dataset rows need stable geometry, clear primary labels, and secondary metadata that can ellipsize without moving the layout. |
| Editorial collections | Storefront collections include hero, ranked, swimlane, spotlight, category, update, and bundle treatments rather than one repeated card. | Output Studio can distinguish headline result, interpretation, table, chart, and reference. Analyze should not imitate a marketing storefront. |
| Segmented groups | `GroupItem` uses 20 dp outer corners, 4 dp inner corners, and 2 dp separation; selected rows become fully rounded. `ARCHITECTURE.md` describes a similar 24/4/2 dp convention, so documentation and code are not identical. | Use one explicitly chosen StatForge token set for settings, variable mapping, and output sections; do not copy both conflicting scales. |
| Expressive selection | Filter choices use M3 `ToggleButton`, with selected tonal/fill treatment and larger targets on wide windows. | Profile selection can use the verified `ButtonGroup`; method filters need visible selected state and overflow behavior. |
| State on the item | Download/install/update state appears on the icon and as supporting text, including determinate circular progress. | Run state belongs beside the method/request and in Output Studio, driven only by actual gateway progress. |
| Action sheets | `OrionSheet` skips partial expansion, caps width at 640 dp, supports animated close, and handles focus separately for TV. | Variable mapping and column inspection should be thumb-reachable sheets on phones and bounded dialogs/panes on large screens. |
| Explicit empty state | `EmptyState` combines an icon, title, and optional explanation with generous centered spacing. | Every workspace needs a specific next action: import/open a sample, choose a method, map variables, or run an analysis. |

Orion's very large `MainViewModel` and pervasive composition locals are not an architectural template for StatForge. The charter requires immutable MVI state, intents, one-shot effects, and a generic `EngineGateway`; those boundaries take precedence.

## 5. Motion and haptics

### Motion: observed system

- Spatial movement and shape changes use spatial spring specs; color and alpha use effects specs. This separation is more coherent than applying one spring everywhere.
- `springClick` scales a pressed card to `0.94`, and a focused TV/keyboard card to `1.04`, using the fast spatial spec. A visible focus ring supports D-pad/keyboard navigation.
- `reveal` staggers only the first eight items by 45 ms per index and translates them by 28 dp; later lazy items appear without entrance animation. Reduced-motion/calm mode bypasses it.
- Shared-element icon hand-off connects catalog cards to detail. State blobs morph toward a circle and rotate 45 degrees on press. Hero art uses slow morphing and parallax.
- The hero pager advances after 5.5 seconds only when relevant, while side-by-side wide cards remain still. Tab switches deliberately swap instantly: the source comments record that composing both heavy screens caused artwork loading and visible lag. Saveable state preserves each tab's scroll position.
- “Disable Animations” supplies a `MotionScheme` whose spatial/effects specs are `snap()`. Calm/reduced-motion paths also disable decorative loops.
- Haptics distinguish light/medium/heavy, selection, success, warning, and error. Selection/light vibrations are throttled to 40 ms, respect a setting, and run off the UI thread. Success/warning/error feedback is tied to outcomes rather than constant decoration.

### Motion: StatForge interpretation

Adopt the **principle** of spatial-versus-effects motion, short press feedback, restrained entrances, shared element continuity where it aids orientation, and a real reduced-motion path. Do not copy Orion's implementation. StatForge motion must never delay a numerical result or imply work that has not occurred. Use haptics for profile changes, canvas snapping, successful completion, and validated warnings; never vibrate continuously during computation.

## 6. Navigation and adaptive layout

### Navigation: observed system

- Width is measured from the actual Compose window container, so split screen and free-form windows affect layout. Classes are compact below 600 dp, medium from 600 to below 840 dp, and expanded from 840 dp.
- Phones default to bottom navigation; wider windows default to a `NavigationRail`, with user overrides for top/bottom docks. Navigation can hide on scroll using an 8 dp nested-scroll threshold.
- `rememberSaveableStateHolder` preserves tab state. Back handling is centralized at the root.
- General readable content is capped at 840 dp; catalog grids are capped at 1200 dp. Classic rows become grids on wide windows using approximately 320 dp columns plus 12 dp spacing.
- Hero cards use a 176 dp height and roughly 420 dp minimum card width on wide screens. Detail becomes two panes only at expanded width: a 340–460 dp information pane (36% with bounds) beside media, within a 1280 dp cap. Smaller windows use one readable column.
- Edge-to-edge content accounts for status/navigation insets. The activity avoids portrait locking for tablets, TVs, and multi-window modes, but still locks some phone-shaped cases.

### Navigation: StatForge interpretation

Use actual window size classes, not device model checks. The four workspaces need bottom pill/horizontal toolbar navigation on compact windows and a rail plus optional list-detail pane on expanded windows. Data grids may use available width because columns carry information; forms and prose retain readable maxima. Do not adopt phone portrait locking, hidden status bars, auto-hiding primary navigation, or Orion's two-dock gesture system: Android 17 adaptivity and predictable access to all four workspaces are more important.

## 7. Loading, empty, error, and recovery states

- `StoreSkeleton` preserves the approximate final footprint: a 176 dp hero placeholder, section titles, icon lanes, or seven list rows. `Skeleton` pulses alpha between 0.45 and 0.9 over 900 ms in reverse mode, or remains static at 0.65 in calm mode.
- Empty catalog/search/favorite states explain the condition; some include a constructive next step.
- Release notes first attempt a cached file, then refresh remotely. Failure with no cache produces an empty/error explanation and an action to open releases externally rather than a blank sheet.
- Detail release notes show a loading indicator while unresolved. Buttons replace their icon with `LoadingIndicator` and disable repeated activation while busy.
- Determinate wavy indicators receive progress normalized to `0..1`; indeterminate indicators are used when no fraction is known.
- Some Orion screens display raw exception messages. That behavior conflicts with StatForge's charter and is explicitly rejected. StatForge will show localized `message_id`/`message_en` plus suggested actions, with technical details only behind the developer-only disclosure.
- Orion's maintenance screen animates a decorative fill. StatForge must not reuse that as computation progress: an actual job uses gateway progress, and an unknown-duration wait is labeled indeterminate.

For StatForge, loading skeletons must match real result/card geometry without fabricating values. Empty, loading, error, offline/cache, canceled, and partial-result states remain distinct and testable.

## 8. Patterns adopted, adapted, and rejected

### Carry into A-008 synthesis

1. Actual-window adaptive classes and saved navigation state.
2. A small set of hierarchical surface treatments instead of uniform cards.
3. Stable list geometry, segmented groups, expressive selected states, and bounded sheets.
4. Spatial/effects motion separation, reduced-motion support, visible keyboard focus, and outcome-based haptics.
5. Footprint-preserving loading placeholders and specific empty/recovery actions.
6. Light/dark/OLED theme previews using real content and independently verified contrast.

### Adapt to statistics rather than copy

- Editorial hierarchy becomes result → interpretation → evidence/table/chart → method reference.
- Icon/state hand-off becomes method → running request → output, with no decorative auto-advancing result carousel.
- Shape morphing is limited to selection/canvas affordances, never numerical marks or axes.
- Dense information uses tabular numerals, accessible contrast, stable column widths, and touch targets of at least 48 dp.

### Do not adopt

Gamification, advertising, AI chat, custom sound/tilt effects, downloaded fonts, screenshot-based theme transitions, global ViewModel composition locals, raw technical errors, decorative progress, automatic hero rotation for results, portrait locks, and hidden/immersive primary system bars.

## 9. Source index

Immutable revision links:

- [README](https://github.com/RookieEnough/Orion-Store/blob/2f6ad989af397c4a2e35b23c5997043a2259fe51/README.md)
- [Architecture and design conventions](https://github.com/RookieEnough/Orion-Store/blob/2f6ad989af397c4a2e35b23c5997043a2259fe51/ARCHITECTURE.md)
- [License](https://github.com/RookieEnough/Orion-Store/blob/2f6ad989af397c4a2e35b23c5997043a2259fe51/LICENSE)
- [Theme](https://github.com/RookieEnough/Orion-Store/blob/2f6ad989af397c4a2e35b23c5997043a2259fe51/app/src/main/java/com/orion/store/ui/Theme.kt)
- [Root navigation](https://github.com/RookieEnough/Orion-Store/blob/2f6ad989af397c4a2e35b23c5997043a2259fe51/app/src/main/java/com/orion/store/ui/Root.kt)
- [Common components and motion](https://github.com/RookieEnough/Orion-Store/blob/2f6ad989af397c4a2e35b23c5997043a2259fe51/app/src/main/java/com/orion/store/ui/Common.kt)
- [Storefront](https://github.com/RookieEnough/Orion-Store/blob/2f6ad989af397c4a2e35b23c5997043a2259fe51/app/src/main/java/com/orion/store/ui/StoreScreen.kt)
- [Adaptive detail](https://github.com/RookieEnough/Orion-Store/blob/2f6ad989af397c4a2e35b23c5997043a2259fe51/app/src/main/java/com/orion/store/ui/Detail.kt)
- [Loading and gates](https://github.com/RookieEnough/Orion-Store/blob/2f6ad989af397c4a2e35b23c5997043a2259fe51/app/src/main/java/com/orion/store/ui/Gate.kt)
- [Cached/loading/empty examples](https://github.com/RookieEnough/Orion-Store/blob/2f6ad989af397c4a2e35b23c5997043a2259fe51/app/src/main/java/com/orion/store/ui/Sheets.kt)

Next input to A-008: retain the adaptive and hierarchical principles above, but define new StatForge-owned tokens and components after the remaining five serial reference studies.
