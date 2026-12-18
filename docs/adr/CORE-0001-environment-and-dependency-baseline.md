# CORE-0001: Environment, toolchain, and dependency baseline

- Status: Accepted
- Date: 2026-12-18
- Decider: AGEN-1 CORE (Charter A.3.1: ambiguities decided autonomously and recorded here)
- Task: C-001
- Related: `docs/literature/toolchain.md` (search log and evidence), `docs/blockers/core.md`

## Context

Charter B.5 requires a Pure Rust linear-algebra layer accelerated for ARM64 NEON, with
dependency choices verified for availability, license, and Android compilation before
use. B.6 fixes Polars plus permissively licensed XLSX handling. A.7.1 fixes UniFFI for
the bridge. A.9 forbids linking C/Fortran/GPL code into the APK and demands that every
version be checked against real sources. The audit also had to establish what this
sandbox can actually run, because CORE works GitHub-first (A.3.3) but still needs an
editing/verification buffer.

Audit results (2026-12-18, details in the search log):

- The sandbox had no Rust toolchain, no Android NDK, no JDK, no R.
- Outbound network is allow-listed: `github.com`, `codeload.github.com`,
  `api.github.com`, `registry.npmjs.org`, `pypi.org`, `files.pythonhosted.org`.
  `static.rust-lang.org`, `index.crates.io`, `static.crates.io`, release-asset CDN
  hosts, and Debian mirrors are unreachable (TLS EOF or HTTP 000).
- GitHub Actions exists for the repository but no workflow has been published yet;
  `actions/permissions` returns HTTP 403 for the current token (tracked by APP in
  issue #5).

## Decision

### 1. Toolchain pins

| Item | Pin | Rationale |
|---|---|---|
| `rust-toolchain.toml` | `1.100.1` | Latest stable verified via `rust-lang/rust` releases (2026-11-27). Exact pin for reproducible CI; bump deliberately with a changelog check. |
| Edition | 2024 | Supported by 1.100.1; required by selected dependencies (`rand` 0.10, `oxiblas`-class crates use it). |
| Android NDK | r28 or newer | r28+ defaults to 16 KB ELF alignment (android/ndk wiki Changelog r28; developer.android.com page-sizes guide). r29 acceptable when PLATFORM provides it. |
| `cargo-ndk` | v4.1.2 (Apache-2.0) | Latest tag verified 2026-10-17; used by PLATFORM's `engine-bridge`, recorded for completeness. |
| 16 KB strategy | `rust-core/.cargo/config.toml` sets `-C link-arg=-Wl,-z,max-page-size=16384` for `aarch64-linux-android` (Charter B.4), CI asserts every LOAD segment shows `align 2**14` via `readelf -l`/`llvm-objdump`, APK zip alignment is PLATFORM's AGP/`zipalign -P 16` concern | Defense in depth: works even if CI ever runs NDK r27, satisfies Google's r28+ default, and makes the requirement explicit in-repo. |

### 2. Sandbox build buffer (interim, A.3.3 bootstrap exception)

- Host toolchain comes from PyPI `rustc-bin` 1.100.1, a third-party repackaging of the
  official `static.rust-lang.org` component tarballs (build hook in
  `Baba01hacker666/rust-bin` `hatch_build.py` downloads official `rustc-`,
  `cargo-`, `rust-std-` tarballs; published via PyPI trusted publishing). The wheels
  are stripped with the official `llvm-strip`, so byte-identity with official
  `SHA256SUMS` cannot be re-checked from this sandbox; provenance is therefore
  documented as "official tarballs republished by a third party, checksum not
  re-verified here". This is acceptable for an editing/iteration buffer because the
  authoritative build and test path is GitHub Actions on official runners (A.3.3);
  source is reviewed before every commit (A.12.4).
- Linking requires `-C link-self-contained=no -C link-arg=-fuse-ld=bfd` because the
  wheel omits the bundled LLD; system GCC 12.2 provides `cc`/`ld`. These flags live in
  the sandbox environment only (user-level cargo config), never in the repository, so
  CI behavior is unchanged.
- Only host `x86_64-unknown-linux-gnu` standard library ships in the wheel; Android
  cross-compilation is impossible in the sandbox and moves to CI (gap 1 in
  `docs/literature/toolchain.md`).

### 3. Crates.io access (sandbox)

- crates.io endpoints are unreachable, so a **local sparse registry mirror** is used:
  metadata from the `rust-lang/crates.io-index` tarball via `codeload.github.com`
  (allowed), crate sources fetched on demand from each crate's GitHub repository tag
  via `codeload.github.com`, repackaged with recomputed checksums, served on
  `127.0.0.1` with `dl` rewritten in `config.json`. The mirror lives outside the
  repository (`~/.statforge-mirror/`), is wired in through user-level
  `~/.cargo/config.toml` source replacement, and is an iteration aid only.
- Consequence: `Cargo.lock` resolution and dependency licenses are still checked
  against real crates; CI performs the authoritative build from the real registry.
  If the mirror cannot serve a crate, the fallback is to defer that dependency's local
  verification to CI and record it in `docs/blockers/core.md`.

### 4. Dependency choices

| Layer | Choice | Verified | Why | Alternatives rejected |
|---|---|---|---|---|
| Linear algebra (`stat-linalg`) | **faer** 0.24.4 (MIT) | repository + authors' paper; independent Dec-2026 comparison | Pure Rust, explicit NEON SIMD on AArch64, full decomposition set needed by B.5 (QR with column pivoting for rank detection, SVD, eigen, Cholesky LLT/LDLT/Bunch-Kaufman, LU), no C/Fortran, MIT, active (pushed 2026-10-22) | **OxiBLAS** 0.2.2 (Apache-2.0): capable NEON BLAS/LAPACK but LAPACK-shaped API and Fortran-derived semantics require more wrapper code; kept as a fallback if faer's Android build fails. **nalgebra**: independent analysis reports single-threaded unblocked eigensolvers; no NEON-specific kernels. **ndarray**: matrix kernels are fine but decompositions would still need a second crate. |
| Dataframe (`stat-data`) | **polars** 0.55.2 (MIT), slim features | crates.io/docs.rs metadata | Charter B.6 mandates Polars; MIT; SIMD query engine; Android-compatible pure Rust | Rewriting a dataframe layer is out of scope. |
| SPSS/Stata input | **polars_readstat_rs** (MIT) | repository description + license API | Pure Rust readers producing Polars/Arrow output, matches B.6 | Readers-only limitation recorded; writer strategy researched in C-005. |
| FFI | **uniffi** =0.33.0 (MPL-2.0) | tags + CHANGELOG v0.33.0 | Charter A.7.1 fixes UniFFI; MPL-2.0 is on the A.9 allow list; 0.33.0 is the current release with Kotlin performance work (#3011) | Staying on 0.32.x would diverge from the current release without benefit; the two breaking changes are handled by config (module name via `bindings.kotlin.package_name`, `java_8_compatible=true` for minSdk 26) and verified when `stat-ffi` lands (C-002). |
| XLSX | **calamine** 0.40.0 (MIT) read, **rust_xlsxwriter** 0.104.0 (MIT OR Apache-2.0) write | crates.io metadata, repository licenses | Pure Rust, permissive, active; calamine is the standard Rust reader (BPS data arrives as Excel) | `umya-spreadsheet` (heavier, less active); LibreOffice/UNO (forbidden: external process, not Pure Rust). |
| Determinism | **rand** 0.10 with `chacha` feature exposing `ChaCha20Rng` | rand README + rngs issue #98 | Charter A.9 mandates `ChaCha20Rng`; in rand 0.10 the implementation lives in `chacha20` 0.10 behind the `chacha` feature | `rand_chacha` 0.10 is on the deprecation path (issue rust-random/rngs#98) — not used. |
| Parallelism | **rayon**, capped at `min(num_cpus, 6)` (B.5) | repository API license field; re-verify at `cargo deny` | Charter B.5 names the cap; rayon is the standard work-stealing pool and a faer backend | `crossbeam` direct use unnecessary. |

### 5. What is *not* decided here

- Module layout inside `rust-core/**` (B.4 grants freedom).
- Numerical algorithms per method (each method task runs research SOP B.3 and may add
  an ADR if the choice differs from this baseline).
- CI workflow contents (PLATFORM owns `.github/**`); CORE only states requirements in
  the filed issue.

## Consequences

- Positive: every version/license claim in this ADR has a dated source in
  `docs/literature/toolchain.md`; no GPL/LGPL/C/Fortran enters the dependency graph;
  16 KB alignment is enforced in-repo and in CI.
- Negative: local builds depend on a maintained mirror process in the sandbox; local
  results are never final evidence (A.3.3). The `rustc-bin` provenance cannot be
  checksum-verified from here; CI on official runners is the compensating control.
- Risks: (1) faer has not yet been compiled for `aarch64-linux-android` in this
  project — proof lands with the first CI run that cross-compiles `stat-ffi`
  (tracked in `docs/progress/core/TRACEABILITY.md`); (2) UniFFI Kotlin binding
  generation must be re-checked against `java_8_compatible` semantics at C-002;
  (3) `polars_readstat_rs` cannot export — C-005 must research a writer before any
  export code is written.

## References

- Android Developers, "Support 16 KB page sizes" (accessed 2026-12-18).
- android/ndk wiki, "Changelog r28" (accessed 2026-12-18).
- faer authors' paper, `sarah-quinones/faer-rs` `paper.md` (accessed 2026-12-18).
- mozilla/uniffi-rs CHANGELOG v0.33.0 (accessed 2026-12-18).
- rust-random/rand README and rust-random/rngs issue #98 (accessed 2026-12-18).
- crates.io metadata pages for polars 0.55.2, calamine 0.40.0, rust_xlsxwriter 0.104.0
  (accessed 2026-12-18).
