# TRACEABILITY AGEN-1 CORE

Matriks persyaratan master prompt → file/modul → tes/bukti. Diperbarui pada setiap Completion Audit (A.3.5 poin 14). Status: `kosong` berarti bukti belum ada.

| Persyaratan | Sumber prompt | File/modul | Tes/bukti | Status |
|---|---|---|---|---|
| Simpan master prompt utuh di repo | A.0 | `docs/agents/core/MASTER_PROMPT.md` | penanda `<!-- END-OF-MASTER-PROMPT CORE -->` | ada |
| LEDGER, JOURNAL, TRACEABILITY | A.0, A.3 | `docs/progress/core/` | file ada | ada |
| Audit lingkungan + ADR CORE-0001 (C-001) | B.13 C-001 | `docs/adr/CORE-0001-environment-and-dependency-baseline.md`, `docs/literature/toolchain.md`, `docs/blockers/core.md` | bigproj + polarsproj build/run lokal; lock 340/340 checksum resmi; JOURNAL 2026-12-18 | ada |
| Permukaan FFI A.7.1 lengkap | A.7.1, B.14.1 | `rust-core/stat-ffi/src/lib.rs` | `stat-ffi/tests/contract.rs`, unit guard | ada (ditulis; hijau menunggu run dev-rust) |
| Katalog `list_methods` semua ID A.8 | A.7.4, B.14.2 | `rust-core/stat-engine/src/catalog.rs` | `tests/catalog_completeness.rs` (bandingkan ekspansi A.8 dari MASTER_PROMPT) | ada (ditulis; hijau menunggu run dev-rust) |
| Metode P1 `implemented` | A.8, B.14.2 | `rust-core/stat-engine/src/methods/{summary,ols}.rs` | `tests/known_answer.rs` (Longley + SPSS), status katalog | ada (ditulis; hijau menunggu run dev-rust) |
| Gerbang B.10 hijau di CI | B.10, B.14.3 | `.github` milik PLATFORM; workspace `rust-core` | run CI | kosong |
| Presisi numerik vs NIST/buku teks | B.10, B.14.4 | `rust-core/stat-engine/tests/known_answer.rs`, `stat-linalg/tests/qr.rs` | known-answer Longley (tol 1e-10 / 5e-9) + SPSS descriptives | ditulis; verifikasi hijau menunggu run dev-rust |
| `docs/literature/` dengan search log & sitasi terverifikasi | B.2, B.14.5 | `docs/literature/{toolchain,skeleton}.md` | log pencarian A–G + pencarian skeleton (uniffi 0.33, Longley NIST, SPSS) | ada |
| Alignment 16 KB `libstatforge.so` | A.9, B.14.6 | `rust-core/.cargo/config.toml` | CI PLATFORM | kosong |
| Lisensi permisif (`cargo deny`) | A.9, B.14.6 | `deny.toml` milik PLATFORM | CI | kosong |
| Kualitas repo A.12 | A.12, B.14.7 | seluruh `rust-core/**` | review diff, clippy | kosong |
| LEDGER `DONE`, dua audit, `FINAL_REPORT.md` | A.3.5, B.14.8 | `docs/progress/core/` | C-052..C-054 | kosong |
