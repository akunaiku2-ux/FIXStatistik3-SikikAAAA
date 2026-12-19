# JOURNAL AGEN-1 CORE

Log bukti kerja. Hanya ditambah di akhir setiap unit kerja. Bahasa Indonesia untuk pemilik; pesan commit/PR bahasa Inggris.

## 2026-12-18 — C-002 walking skeleton ditulis (branch `arena/18c666af-fixstatistik3-sikikaaaa`)

- Branch `arena/e09150ce-…` pr_merged ke main (`4266394`, PR #52); sesi
  dipindahkan ke branch baru dari main. Artefak C-002 yang tertulis sebelum
  wipe dipulihkan: `docs/literature/skeleton.md`, `rust-core/` root,
  `stat-linalg`, `stat-data`.
- Ditulis pada unit ini: `stat-engine` (error, catalog berisi 292 ID hasil
  ekspansi A.8, request/result/job/validate/export,
  `methods/{mod,summary,ols}`), `stat-lang` (kontrak jujur: bahasa dikenal →
  `E_METHOD_NOT_IMPLEMENTED` subset), `stat-ffi` (UniFFI 0.33 proc-macro:
  `setup_scaffolding!`, `Session`/`Job`, `catch_unwind` → `E_INTERNAL`),
  `lib.rs`, serta tes: known-answer Longley (NIST Stata do-file), SPSS
  descriptives, completeness katalog vs tabel A.8, validate/export, kontrak
  FFI.
- Riset tercatat di `docs/literature/skeleton.md` baris 3 (3 pencarian web:
  API proc-macro uniffi 0.33, nilai bersertifikat NIST Longley, formula
  descriptives SPSS).
- ID metode mengikuti tabel A.8: `general.descriptives.summary` dan
  `general.reg.ols` (dicek ulang terhadap MASTER_PROMPT L239/L254).
- Belum diverifikasi lokal (sandbox tanpa cargo); verifikasi pertama =
  dispatch `dev-rust` di GitHub (B.11). Menunggu commit + Draft PR + run CI.

## 2026-12-18 — Sesi lanjutan (branch `arena/e09150ce-fixstatistik3-sikikaaaa`)

- Branch lama (`f85b605f`) dipr_merged; sandbox dibangun ulang penuh (semua artefak lokal hilang). LEDGER C-001 di-set `IN_PROGRESS` kembali.
- Toolchain buffer: venv `/tmp/rustenv` dengan `rustc-bin` 1.100.1 (PyPI; rustc+cargo+rust-std host, pihak ketiga). Wrapper `~/.statforge-mirror/cargo` (lockfix → build → retry → lockfix) + `~/.cargo/config.toml` (source replacement sparse lokal).
- Mirror: `serve.py` + `lockfix.py` ditulis ulang (perbaikan sesi lama dipulihkan: pin-keep, symlink materialisasi, root-only `target`, size gate 1.600.000 KB / 400 MB, phase1 head-propagation + phase2 throttled search, `_warm_latest`). Indeks dari tarball `rust-lang/crates.io-index` (codeload, master): 933 entri, 8.0 GB. Seed `repos.json` 67 entri (daftar 224 sesi lama ikut hilang; digambar ulang). Smoke: config.json OK, sparse `se/rd/serde` OK, `dl/serde/1.0.230` 200, sha256==cksums cocok, errors.log kosong.
- Dokumen C-001 ditulis ulang: ADR CORE-0001 (pin Rust 1.100.1, NDK r28+, cargo-ndk 4.1.2, faer 0.24.x, polars =0.55.2, uniffi =0.33.0, rand 0.10 `chacha`→ChaCha20Rng, calamine 0.40.0 + rust_xlsxwriter 0.104.0, rayon cap 6, polars_readstat_rs read-only), `docs/literature/toolchain.md` (log pencarian A–G), `docs/blockers/core.md` (B-0001..0013), LEDGER C-001 + Catatan lingkungan diperbarui.
- Validasi (hasil, 2026-12-18): `bigproj` (faer+uniffi+rand+rayon) BUILD_RC=0, binary `deps-ok`; `polarsproj` (polars `=0.55.2`, fitur lazy/csv/parquet/strings) BUILD_RC=0, RUN_RC=0 (group-by lazy + roundtrip CSV, keluaran tabel 2 baris + `polars scale check OK`). Audit `Cargo.lock` polarsproj: 342 paket — 340 checksum registry identik dengan indeks resmi crates.io, 1 sumber git (`object_store` — patch wajib polars, lihat di bawah), 0 penyimpangan. `lockfix original` mengembalikan lock setelah build (340 checksum resmi ditulis ulang).
- Rantai defect bootstrap polars (9 percobaan build → VALIDATED; semua artefak cacat dibuang + cksums dihapus sebelum build ulang): (1) `ring` 0.17.14 — `pregenerated/` hanya ada di .crate terbitan, bukan di git → `RING_PREGENERATE_ASM=1` sekali lalu env dilepas; (2) `idna` — seed salah (salinan vendore vercel) → `servo/rust-url@aae60cff`; (3) `adler2` — seed fork Verus → `oyvindln/adler2@89a031a0`; (4) `zstd-sys` — tarball codeload tidak memuat konten submodule `zstd/` → `serve.py` ditambah `_overlay_submodules` (baca `.gitmodules`, gitlink mode `160000` via trees API `?recursive=1`, kemas ulang tarball submodule per commit); (5) `lz4-sys` 1.11.1 — seed menunjuk commit ber-versi 1.11.0 → di-walk ulang ke `10xGenomics/lz4-rs@85a909fa` (juga lewat overlay submodule `liblz4`); (6) `object_store` 0.13.2 — polars-io memanggil `ClientOptions::with_dns_resolver` yang tidak ada di rilis crates.io (polars sendiri mem-patch ke fork `kdn36/arrow-rs-object-store@f50a6e5c`, lihat `[patch.crates-io]` di root `pola-rs/polars@d7488c71`, PR apache/arrow-rs-object-store#728) → polarsproj memakai patch identik dengan repositori polars; (7) `nix` 0.31.4 (dependensi `fs` hasil patch) di-seed `nix-rust/nix`; (8) disk penuh 100% saat link → cache tarball repos (3,8 GB) + target bigproj (834 MB, sudah tervalidasi) dibuang; (9) `ld.bfd` OOM (RSS >3,5 GiB, RAM sandbox 3,8 GiB) → `[profile.dev] debug = 0` di polarsproj. Setelah itu build+run hijau.
- Penutupan C-001: LEDGER C-001 → DONE, baris TRACEABILITY diisi; commit + push dengan trailer `Agent: core`; PR dibuat, review 2 putaran dijalankan sesuai SOP D.2, merge setelah kedua putaran lolos.

## 2026-12-18 — Inisialisasi sesi (A.0)

- Identitas dibaca dari master prompt terlampir: AGEN-1 `CORE`.
- `gh auth status`: masuk sebagai `akunaiku2-ux` (GH_TOKEN), izin repo `ADMIN`, `main` hanya berisi `LICENSE` (komit `981bd10`). Belum ada CI, belum ada dokumen agen lain.
- `git config user.name` = `StatForge CORE Agent`; email akun dibiarkan.
- Master prompt disimpan utuh (67.562 byte, identik byte dengan lampiran) ke `docs/agents/core/MASTER_PROMPT.md`; salinan kerja `MASTER_PROMPT_CORE.md` (untracked) di akar workspace. Penanda `<!-- END-OF-MASTER-PROMPT CORE -->` cocok; 2 judul `# BAGIAN` dan 29 judul `## ` sesuai sumber.
- `docs/progress/core/LEDGER.md` dibuat dari tabel B.13 (C-001..C-054, seluruhnya `TODO`); `TRACEABILITY.md` dibuat kerangka.
- Penyimpangan mekanis tercatat di LEDGER: platform Arena memaksa satu branch `arena/f85b605f-fixstatistik3-sikikaaaa`; prefix `agent-core/` tidak dapat dipakai. Substansi aturan (tidak sentuh jalur orang lain, trailer `Agent: core`, Conventional Commits, PR ke `main`) dipatuhi.
- Langkah berikutnya: commit bootstrap, push, PR, merge (Pengecualian Bootstrap A.3.3 poin 11 — belum ada CI), lalu tugas C-001.
