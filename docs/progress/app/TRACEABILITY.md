# TRACEABILITY AGEN APP

Matriks ini diinisialisasi pada A.0 dan diperbarui bersama bukti setiap tugas. Status `PLANNED` berarti bukti belum diklaim.

| Persyaratan | Implementasi/dokumen yang diharapkan | Verifikasi/bukti yang diharapkan | Status |
|---|---|---|---|
| A.0 Prompt utuh dan memori kerja | `docs/agents/app/MASTER_PROMPT.md`; `docs/progress/app/{LEDGER,JOURNAL,TRACEABILITY}.md` | `cmp` byte-for-byte, penanda akhir, jumlah judul; PR #2 dan squash commit `2865f39` | DONE |
| A.3 Eksekusi serial dan bukti jujur | LEDGER dan JOURNAL | Satu `IN_PROGRESS` maksimum; tautan pemeriksaan pada setiap tugas selesai | PLANNED |
| A.4 Kepemilikan jalur | Perubahan hanya pada wilayah APP | Review diff dan `git status` sebelum commit | IN_PROGRESS |
| A.5 Git dan PR profesional | Commit Conventional Commit dengan trailer `Agent: app` | Review staged diff dan riwayat PR | IN_PROGRESS |
| A.9/A-001 Toolchain dan API Expressive | `docs/adr/APP-0001-android-toolchain.md`; `docs/blockers/app.md` | Metadata/POM resmi, API reference, checksum Gradle; PR #6/commit `bb42803`; Issue #5 untuk CI | DONE |
| A.7.2 Antarmuka engine | `android-app/engine-api/` | Tes kontrak dan fixture JSON | PLANNED |
| A.7.3–A.7.6 Data, katalog, guard, dan galat | Parser/model generik dan pemeta pesan | Fixture bentuk kontrak; tes field tak dikenal dan galat manusiawi | PLANNED |
| B.2 Struktur Gradle dan arsitektur MVI | `android-app/` sesuai modul yang ditetapkan | `assembleDebug`, `testDebugUnitTest`, `lintDebug` pada CI bila tersedia | PLANNED |
| B.3/A-002 Referensi Orion-Store | `docs/design/references/orion-store.md` | Revisi `2f6ad989af397c4a2e35b23c5997043a2259fe51`; PR #9/commit `75ac6bc`; lisensi/atribusi; Issue #8 | DONE |
| B.3/A-003 Referensi compose-samples | `docs/design/references/compose-samples.md` | Revisi `924e1b5587f54f1a8b48c39aee0f30c2f503f97d`; PR #10/commit `f59d817`; 83 tautan tervalidasi; Apache-2.0/OFL; studi statis | DONE |
| B.3/A-004 Referensi Material-3-Design-Kit | `docs/design/references/material-3-design-kit.md` | Revisi `4d26a5a84cb594b6f3150e2220e3d0a60c904251`; PR #11/commit `d350aed`; 25 sumber + dua tes; 36 tautan/kontras tervalidasi; provenance dan studi statis | DONE |
| B.3/A-005 Referensi Rhythm | `docs/design/references/rhythm.md` | Revisi `a5d230d5fe7dfb4b056a8158357bed826f0a84ea`; PR #14/commit `8d0281832885dfbd6e90dcde62f44a5cbf839541`; hash studi terverifikasi pada `main`; 136 tautan immutable unik/anchor, inventaris, lisensi/atribusi, delapan tes yang dibaca, dan cakupan penuh-parsial tervalidasi; batas studi statis dan Issue #5/#8 terdokumentasi | DONE |
| B.3/A-006 Referensi getartcraft.com | `docs/design/references/getartcraft.md` | PR #24/commit `961f96f61158de898939cb23d161b9934b0ba612`; hash studi `f0234be7b74c3059137f1df898ba75a009d1288e6b509ad14307da7b9f480666` terverifikasi pada `main`; 106 tautan pinned/45 file, 25 baris cakupan UI/model, 14 hash teks, delapan PNG, 40 anchor, aritmetika/kontras; `ci-guard` run `50301220080` sukses; lisensi/atribusi dan batas studi statis terdokumentasi; Issue #5/#8 tetap terbuka | DONE |
| B.3/A-007 Referensi storytold | `docs/design/references/storytold.md` | PR #29/commit `6bf8ed018bddb3b68a6e60055bb79d5fd902b2bc`; SHA-256 `a7393d56da679584c47f811bc125e490733af0a92af201192fb26388fcc6d784` terverifikasi pada `main`; 94 identitas blob, 267 tautan pinned, cakupan 49 Full/33 Partial/12 Inventory, 23 rasio statis, 162 grup semantik/lisensi, metadata revisi/tree/unduhan; `ci-guard` run `50312328171` sukses; lisensi/atribusi dan batas studi statis terdokumentasi; tidak ada runtime reference atau reuse kode/aset; Issue #5/#8 tetap terbuka | DONE |
| B.3 Bahasa desain | Enam catatan referensi dan `docs/design/design-language.md` | Kriteria tetap: sumber dan lisensi terdokumentasi; token tercermin pada design system. Bukti saat ini: spesifikasi A-008 ter-merges melalui PR #31/commit `312f90095c4071b455cdfa78234c8c03fdfc7ee5`; SHA-256 `2cf2052a19f2467ce99f353a7a6a790ff5c9e697c8a027ad31984a1aa3039d46`; `ci-guard` run `50324506620` sukses dan auditor statis nol galat. Implementasi token pada design system serta verifikasi resolved/dynamic/rendered/runtime masih belum diklaim dan tetap pada tugas serial A-011/A-032 yang TODO; Issue #5/#8 tetap terbuka. | IN_PROGRESS |
| B.4 Enam hukum kemudahan pengguna | Alur sample, katalog generik, guard, undo/redo, auto-save, galat manusiawi | Tes untuk setiap hukum termasuk tiga ketukan | PLANNED |
| B.5 Empat workspace | Data Studio, Analyze & Console, Model Canvas, Output Studio | Tes navigasi, fungsi, rendering, dan integrasi gateway | PLANNED |
| B.6 Gerbang tes | Unit, lint, UI, performa, dan assemble | Hasil GitHub Actions atau pengecualian sementara yang didokumentasikan | PLANNED |
| B.10 Definition of Done | Seluruh A-001 s.d. A-040 | Dua audit, TRACEABILITY lengkap, dan FINAL_REPORT | PLANNED |
