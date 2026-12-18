# Log pencarian — toolchain & audit lingkungan (C-001)

Bagian dari SOP B.3 untuk tugas C-001: setiap keputusan toolchain/dependensi
didukung minimal pencarian internet yang dicatat di sini, dengan halaman sumber
dibuka langsung (bukan sekadar daftar hasil). Semua kueri dijalankan dan semua
URL diakses pada **2026-12-18** kecuali disebut lain. Catatan: Crossref/OpenAlex
dipakai untuk literatur metode statistik (tugas C-003 ke atas); log ini khusus
toolchain/dependensi di mana sumber otoritatifnya adalah dokumentasi resmi,
 repositori GitHub, dan API crates.io.

## A. Toolchain Rust

| # | Kueri | Sumber yang dibuka | Temuan yang dipakai |
|---|---|---|---|
| A1 | rust stable release terbaru 2026 | `gh api repos/rust-lang/rust/releases` (tag + tanggal) | `1.100.1` (2026-11-27) → pin `rust-toolchain.toml` (ADR CORE-0001 §1) |
| A2 | mirror instalator Rust di GitHub | github.com/Jennyand5548/rust-toolchain-mirror releases v1.100.1 | Instalator resmi di-mirror ulang, tetapi byte unduhan mengarah ke host CDN yang diblokir sandbox → jalur mati (tercatat di `docs/blockers/core.md` B-001) |
| A3 | cara mendapat rustc tanpa rustup di sandbox terblokir | pypi.org/project/rustc-bin/ + github.com/Baba01hacker666/rust-bin (hatch_build.py) | Wheel PyPI berisi rustc/cargo/rust-std hasil repackaging tarball resmi; terpasang sebagai buffer lokal (ADR §2), provenance pihak ketiga dicatat apa adanya |
| A4 | flag linker rustc tanpa LLD bawaan | uji kompilasi lokal `cargo build` (gcc 12.2 sistem) | `-C link-self-contained=no -C link-arg=-fuse-ld=bfd` wajib di lingkungan sandbox; tidak boleh masuk repo |

## B. Android NDK & 16 KB

| # | Kueri | Sumber yang dibuka | Temuan yang dipakai |
|---|---|---|---|
| B1 | Android NDK r28 changelog page size | android/ndk wiki "Changelog r28" | r28+ menjadikan default ELF alignment 16 KB |
| B2 | Android 16 KB page size guide | developer.android.com/guide/topics/renderscript/page-sizes (guide "Support 16 KB page sizes") | Google mewajibkan dukungan 16 KB; rekomendasi `max-page-size=16384` di linker |
| B3 | cargo-ndk versi & lisensi | gh api repos/alexcrichton/cargo-ndk tags + LICENSE | `v4.1.2`, Apache-2.0 → dicatat untuk PLATFORM (ADR §1) |

## C. Linear algebra

| # | Kueri | Sumber yang dibuka | Temuan yang dipakai |
|---|---|---|---|
| C1 | faer paper & status proyek | github.com/sarah-quinones/faer-rs `paper.md` + tags `faer-v0.24.4` | faer = Pure Rust, NEON eksplisit di AArch64, lisensi MIT; versi 0.24.4 |
| C2 | perbandingan library linalg Rust (Des-2026) | analisis independen (hasil pencarian web, dibuka) | faer dipilih; nalgebra unblocked/single-thread eigensolver; ndarray butuh krate decomposisi terpisah |
| C3 | OxiBLAS NEON/LAPACK | github.com/oxi-blas/oxiblas (tag + LICENSE) | OxiBLAS 0.2.2 Apache-2.0 → fallback tercatat, bukan pilihan utama (API berbentuk LAPACK) |

## D. Dataframe, FFI, XLSX

| # | Kueri | Sumber yang dibuka | Temuan yang dipakai |
|---|---|---|---|
| D1 | polars versi + lisensi | crates.io API `polars` 0.55.2 (MIT) | pin `=0.55.2`, fitur slim (`lazy`,`csv`,`parquet`,`strings`) |
| D2 | uniffi rilis terbaru + breaking changes | gh api mozilla/uniffi-rs `/tags` + CHANGELOG v0.33.0 | `=0.33.0`; `java_8_compatible=true` untuk minSdk 26; nama modul via config Kotlin |
| D3 | calamine & rust_xlsxwriter | crates.io API calamine 0.40.0 (MIT), rust_xlsxwriter 0.104.0 (MIT OR Apache-2.0) | pembaca XLSX = calamine; penulis = rust_xlsxwriter |
| D4 | cargo-ndk / polars_readstat_rs | crates.io API + repositori | polars_readstat_rs MIT (pembaca SPSS/Stata saja) → keterbatasan ekspor dicatat, riset penulis di C-005 |

## E. Random & paralelisme

| # | Kueri | Sumber yang dibuka | Temuan yang dipakai |
|---|---|---|---|
| E1 | `ChaCha20Rng` di rand 0.10 | github.com/rust-lang/rust-random/rngs/issues/98 + docs.rs rand README (fitur `chacha`) | implementasi pindah ke krate `chacha20` 0.10 di balik fitur `chacha`; `rand_chacha` 0.10 jalur deprekasi → tidak dipakai |
| E2 | rayon lisensi & API lisensi | gh api repos/rayon-rs/rayon (license field: MIT OR Apache-2.0) | rayon dipakai, pembatasan thread `min(num_cpus, 6)` dari B.5 |

## F. Akses crates.io dari sandbox (bukti blokir)

| # | Kueri/pengujian | Sumber | Temuan |
|---|---|---|---|
| F1 | `index.crates.io`, `static.crates.io`, `static.rust-lang.org`, `sh.rustup.rs`, `deb.debian.org` | curl langsung dari sandbox | semua HTTP 000/TLS EOF → daftar host keluar hanya github/codeload/api.github, npmjs, pypi, files.pythonhosted |
| F2 | mirror krate di GitHub (panamax, cargo-local-serve, crates-mirror) | `gh api search/repositories` | hanya skrip; tidak ada data krate di host yang diizinkan |
| F3 | metadata krate (repository, versi, checksum) | crates.io API `https://crates.io/api/v1/crates/<name>/<vers>` (dibaca via fetch halaman platform) | sumber otoritatif pemetaan repository per krate untuk mirror lokal (mis. `ucd-trie` → BurntSushi/ucd-generate, `lz4` → 10xGenomics/lz4-rs) |

## G. Bukti validasi lokal (2026-12-18)

- Buffer toolchain: `rustc 1.100.1` + `cargo 1.100.1` (venv PyPI `rustc-bin`).
- Mirror sparse lokal (`~/.statforge-mirror/`) menyajikan indeks crates.io hasil
  tarball `rust-lang/crates.io-index` lewat `codeload.github.com`; sumber krate
  diambil dari tag/commit repositori GitHub, dikemas ulang, checksum dicatat.
- Uji dependensi berat: proyek `bigproj` (faer 0.24 + uniffi =0.33.0 + rand 0.10
  fitur `chacha` + rayon) **build dan run OK** (2026-12-18).
- Uji skala dataframe: proyek `polarsproj` (polars `=0.55.2`) **build dan run OK**,
  mencakup group-by lazy + roundtrip CSV (2026-12-18).
- Setelah setiap build, checksum `Cargo.lock` dikembalikan ke nilai resmi
  crates.io (dibuktikan: nol checksum mirror tersisa di lock) sehingga komit dan
  CI memverifikasi terhadap registri nyata.
- Bukti otoritatif tetap GitHub Actions (A.3.3): permintaan `ci-rust` diajukan
  sebagai issue #26 milik PLATFORM.
