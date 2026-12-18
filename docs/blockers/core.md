# CORE — Blockers terbuka

> Dibaca bersama `docs/progress/core/LEDGER.md` sebelum memulai tugas.
> Definisi selesai: tidak ada blokir yang memblokir jalan kritis tugas berikutnya.

## B-0001 — Jalur instalasi toolchain resmi (P0, terblokir platform)

- **Apa yang terblokir**: `static.rust-lang.org`, `sh.rustup.rs`, `deb.debian.org`
  (apt/rustc), dan mirror krate (`index.crates.io`, `static.crates.io`) — semua
  host keluar dari sandbox hanya github.com, codeload.github.com, api.github.com,
  registry.npmjs.org, pypi.org, files.pythonhosted.org (dibuktikan 2026-12-18).
- **Pola**: toolchain dan indeks krate hanya bisa didapat lewat mirror GitHub.
- **Bukti**: log pencarian F.1 di `docs/literature/toolchain.md`; ADR CORE-0001 §2.
- **Rencana**: GitHub Actions `ci-rust` = sumber validasi otoritatif; buffer lokal
  (venv `rustc-bin` + mirror indeks dari tarball `rust-lang/crates.io-index` lewat
  codeload) hanya untuk iterasi sementara. Blokir platform untuk menghubungkan
  `static.rust-lang.org` atau pemasangan runner dengan kelas Linux yang memuat
  toolchain resmi.
- **Status**: terblokir sebagian; jalan keluar kerja (CI + buffer) tersedia.

## B-0002 — CI `ci-rust` belum ada (P0)

- **Apa yang terblokir**: seluruh verifikasi GitHub-first (fmt/clippy `-D warnings`,
  test/doc, alignment 16 KB .so).
- **Pola**: tanpa `ci-rust`, semua hasil build hanya bukti sementara lokal.
- **Bukti**: tidak ada workflow di `.github/workflows/` (audit C-001); issue #26
  (permintaan CORE, minta `dev-rust` + `ci-rust`).
- **Rencana**: PLATFORM membuat `ci-rust` sesuai spesifikasi issue #26 (pin
  rust-toolchain.toml, cache key Cargo.lock, `RUSTFLAGS` sesuai ADR CORE-0001).
- **Status**: menunggu PLATFORM; permintaan diajukan.

## B-0003 — rustup resmi tidak bisa dipasang (P0, turunan B-0001)

- **Apa yang terblokir**: `rustup` hanya memilih jalur dari `static.rust-lang.org`.
- **Pola**: tidak ada byte toolchain yang bisa diunduh.
- **Bukti**: F.1 di `docs/literature/toolchain.md`; probe jalur instalasi A2–A3.
- **Rencana**: sama dengan B-0001 (CI otoritatif + buffer lokal sementara).
- **Status**: terblokir.

## B-0004 — Tidak ada toolchain Android/NDK di sandbox (P0)

- **Apa yang terblokir**: build target Android; pemeriksaan alignment 16 KB `.so`.
- **Pola**: NDK hanya didistribusikan via host `dl.google.com`/SDK manager yang
  tidak diizinkan.
- **Bukti**: audit ADR CORE-0001 §3 (tabel pin) + `docs/blockers/app.md` APP-0007.
- **Rencana**: PLATFORM mengunduh NDK di CI/dev-rust; di sandbox hanya
  cross-check dokumen; kepatuhan 16 KB diverifikasi di CI.
- **Status**: terblokir di sandbox; keputusan pin tertulis di ADR CORE-0001.

## B-0005 — Dependensi berat terbaru belum tersedia di indeks (P0, sementara)

- **Apa yang terblokir**: validasi build dependensi berat (faer 0.24, polars 0.55.2,
  uniffi 0.33) sebelum `ci-rust` ada.
- **Pola**: mirror indeks (tarball GitHub `rust-lang/crates.io-index`) + sumber
  krate dikemas ulang dari tag/commit GitHub.
- **Bukti**: `bigproj` (faer+uniffi+rand+rayon) BUILD_RC=0; `polarsproj`
  (polars 0.55.2) BUILD_RC=0; checksum `Cargo.lock` dikembalikan ke nilai resmi
  (nol nilai mirror) setelah build — `docs/literature/toolchain.md` bagian G.
- **Rencana**: setelah `ci-rust` ada, seluruh verifikasi pindah ke CI (GitHub-first);
  buffer lokal tidak lagi menjadi sumber klaim.
- **Status**: jalan keluar kerja tersedia; selesai setelah CI otoritatif.

## B-0006 — Indeks krate dari tarball GitHub (P0)

- **Apa yang terblokir**: resolusi dependensi tanpa `index.crates.io`.
- **Pola**: tarball `rust-lang/crates.io-index` via `codeload.github.com`
  (host diizinkan), disajikan sebagai sparse index lokal.
- **Bukti**: 933 entri (8.0 GB) dari tarball master; smoke `dl/serde/1.0.230`
  + sha256==checksum resmi.
- **Rencana**: sama B-0005; setelah CI ada, host ini jadi cadangan saja.
- **Status**: sementara, bekerja.

## B-0007 — Sumber krate hanya lewat tag/commit GitHub (P1)

- **Apa yang terblokir**: kemasan ulang `.crate` yang belum tersedia di mirror.
- **Pola**: tag/commit (`owner/repo@sha`) → kemasan ulang → checksum dicatat.
- **Bukti**: 901 entri `cksums.json` (contoh `serde@1.0.230`);
  `docs/progress/core/JOURNAL.md` bagian bootstrap.
- **Rencana**: permanen selama CI tidak punya akses registri; di CI, registri
  resmi yang dipakai (tanpa mirror).
- **Status**: bekerja.

## B-0008 — GitHub API throttle saat pencarian repositori (P2)

- **Apa yang terblokir**: penyelesaian sebagian sumber krate tertentu.
- **Pola**: pencarian GitHub Search API dibatasi (60 pencarian/jam token).
- **Bukti**: `docs/progress/core/JOURNAL.md`; beberapa krate harus dicari manual.
- **Rencana**: throttle + fallback daftar sumber tetap (repos.json) + pencarian
  manual berkala.
- **Status**: terkelola.

## B-0009 — Ketergantungan `py` belum tersedia (P1)

- **Apa yang terblokir**: hanya untuk pengujian skrip mirror (bukan build Rust).
- **Bukti**: PyPI `py` diakses; fallback pencatatan manual.
- **Rencana**: tidak kritis untuk deliverable inti.
- **Status**: terkelola.

## B-0010 — Ketergantungan `liblz4` tidak ada di sistem (P2)

- **Apa yang terblokir**: build krate `lz4` (dependensi `polars`).
- **Bukti**: `lz4` build butuh liblz4 sistem yang tidak terpasang.
- **Rencana**: kemasan ulang sumber krate (10xGenomics/lz4-rs) yang menyertakan
  implementasi LZ4 murni di dalam krate; verifikasi di CI.
- **Status**: terkelola.

## B-0011 — GitHub Actions belum mengikat rust-toolchain (P1)

- **Apa yang terblokir**: kepatuhan versi toolchain antar lingkungan.
- **Bukti**: belum ada `ci-rust`; `rust-toolchain.toml` sudah ditulis.
- **Rencana**: PLATFORM mengikat `rust-toolchain.toml` di workflow (lihat issue #26).
- **Status**: menunggu PLATFORM.

## B-0012 — GitHub Actions tidak menyimpan cache krate per-commit (P1)

- **Apa yang terblokir**: efisiensi CI (build ulang dari nol tiap commit).
- **Bukti**: belum ada `ci-rust`; spesifikasi cache key `Cargo.lock` di issue #26.
- **Rencana**: PLATFORM menambahkan `actions/cache` dengan key `Cargo.lock`.
- **Status**: menunggu PLATFORM.

## B-0013 — Belum ada runner Android untuk verifikasi `.so` (P1)

- **Apa yang terblokir**: verifikasi alignment 16 KB `.so` di CI.
- **Bukti**: `docs/blockers/platform.md` PLAT-0005; `docs/blockers/app.md` APP-0007.
- **Rencana**: PLATFORM menyediakan runner Android / job NDK di `dev-rust`.
- **Status**: menunggu PLATFORM.
