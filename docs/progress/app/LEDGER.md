# LEDGER AGEN APP

Sumber tugas: `docs/agents/app/MASTER_PROMPT.md`, CHARTER v2.0.0 dan Bagian B.9.
Eksekusi bersifat serial: hanya satu tugas boleh berstatus `IN_PROGRESS`.
Kriteria umum setiap tugas: hasil sesuai cakupan, pemeriksaan relevan lulus di GitHub Actions bila workflow yang relevan tersedia, dokumentasi diperbarui, diff ditinjau sendiri, dan perubahan digabung melalui PR. Bila CI belum tersedia, pengecualian bootstrap A.3.3 butir 11 berlaku dan keterbatasan bukti dicatat apa adanya.

| ID | Tugas | Kriteria selesai khusus | Status | Bukti |
|---|---|---|---|---|
| A-001 | Audit lingkungan & ADR-0001 | JDK/SDK/Gradle dan kapabilitas `gh`/CI diaudit; versi AGP, Kotlin, Compose, Material 3, serta compileSdk diverifikasi dari sumber resmi; keputusan dicatat di `docs/adr/APP-0001-*`. | DONE | ADR-0001 dan blocker ter-merges melalui PR #6, squash commit `bb428039c0a5c07bec34ab09bde7a04c526f3e00`; sumber resmi tercantum dalam ADR. CI tidak tersedia dan tidak diklaim; Issue #5 terbuka untuk PLATFORM. |
| A-002 | Studi desain: Orion-Store | README dan struktur UI dipelajari; temuan konkret, lisensi, dan atribusi dicatat di `docs/design/references/orion-store.md`. | DONE | Studi pada revisi `2f6ad989af397c4a2e35b23c5997043a2259fe51` ter-merges melalui PR #9, squash commit `75ac6bc0e695d138d759a05906b1983c4a532629`; lisensi/atribusi dan batas studi statis terdokumentasi. Issue #8 terbuka untuk klarifikasi reuse. |
| A-003 | Studi desain: compose-samples | Praktik Compose adaptif/arsitektur dipelajari; temuan, lisensi, dan atribusi dicatat di `docs/design/references/compose-samples.md`. | DONE | Studi revisi `924e1b5587f54f1a8b48c39aee0f30c2f503f97d` ter-merges melalui PR #10, squash commit `f59d817e36d89b9cfc87af92a1972c046aa7010a`; 83 tautan sumber tervalidasi, lisensi/atribusi dan batas studi statis terdokumentasi. |
| A-004 | Studi desain: Material-3-Design-Kit | Token dan komponen M3 dipelajari; temuan, lisensi, dan atribusi dicatat di `docs/design/references/material-3-design-kit.md`. | DONE | Studi revisi `4d26a5a84cb594b6f3150e2220e3d0a60c904251` ter-merges melalui PR #11, squash commit `d350aed22bb84068d5d57e2e115427c434c5978b`; 25 sumber Kotlin, dua tes template, 36 tautan, dan tabel kontras tervalidasi tanpa klaim build/render/tes. |
| A-005 | Studi desain: Rhythm | Interaksi, motion, dan layar padat informasi dipelajari; temuan, lisensi, dan atribusi dicatat di `docs/design/references/rhythm.md`. | DONE | Studi revisi `a5d230d5fe7dfb4b056a8158357bed826f0a84ea` ter-merges melalui PR #14, squash commit `8d0281832885dfbd6e90dcde62f44a5cbf839541`; SHA-256 studi `2cddeade0646fde909036907cad63a09c78f10fac96a839ec665f1ab79e32abb` terverifikasi pada `origin/main`. 136 tautan immutable unik/anchor, inventaris, lisensi, delapan tes yang dibaca, dan tabel cakupan penuh/parsial divalidasi. Tidak ada build/render/tes/runtime audit atau reuse kode/aset; Issue #5/#8 tetap terbuka. |
| A-006 | Studi desain: getartcraft.com | Karakter visual editorial/kreatif dipelajari dari sumber yang dapat diakses; temuan dan atribusi dicatat jujur di `docs/design/references/getartcraft.md`. | DONE | Studi website mutable serta revisi terpin DesignCraft `5c5d0323882f6a628d80e00712af34866c8d8df6` dan GridCraft `3c079953f7863e417e1d735515bc20c1dd90760b` ter-merges melalui PR #24, squash commit `961f96f61158de898939cb23d161b9934b0ba612`; SHA-256 studi `f0234be7b74c3059137f1df898ba75a009d1288e6b509ad14307da7b9f480666` terverifikasi pada `origin/main`. Validator bukti lokal memeriksa 106 tautan pinned pada 45 file, 25 baris cakupan UI/model, 14 hash teks, delapan PNG, 40 anchor, aritmetika, dan kontras; `ci-guard` run `50301220080` sukses. Lisensi/atribusi, cakupan penuh-parsial, dan batas studi statis terdokumentasi. Tidak ada build/render/tes/runtime audit atau reuse kode/aset; Issue #5/#8 tetap terbuka. |
| A-007 | Studi desain: storytold | Karakter visual/produk dan pola UI dipelajari; temuan, lisensi, dan atribusi dicatat di `docs/design/references/storytold.md`. | IN_PROGRESS | Diaktifkan melalui closeout terpisah setelah merge studi A-006 PR #24/commit `961f96f61158de898939cb23d161b9934b0ba612` terverifikasi. `docs/design/references/storytold.md` belum dibuat dan belum ada temuan atau klaim studi. Sumber berikutnya `https://github.com/storytold`; cakupan, lisensi, dan atribusi akan dicatat terpisah. |
| A-008 | Sintesis bahasa desain | `docs/design/design-language.md` memuat token terpadu, tipografi, warna, bentuk, motion, komponen, aksesibilitas, dan alasan keputusan berdasarkan A-002 s.d. A-007. | TODO | Belum ada. |
| A-009 | Kerangka Gradle | Settings auto-include dan kondisi `engine-bridge`, root build, wrapper, properties, katalog versi, serta modul yang kompilasi tersedia; `assembleDebug` hijau pada jalur verifikasi yang berlaku. | TODO | Belum ada. |
| A-010 | `engine-api` | Antarmuka A.7.2, model/parser JSON toleran field tak dikenal, pemeta galat, dan `EngineGatewayLoader` tersedia dengan tes fixture. | TODO | Belum ada. |
| A-011 | `core-designsystem` | Tema Material 3 Expressive, tipografi `tnum`, warna dinamis/akademik, AMOLED, dan komponen dasar tersedia dengan tes relevan. | TODO | Belum ada. |
| A-012 | `core-common` | Formatter angka APA, dispatcher, dan helper i18n `values-in`/`values` tersedia dengan tes relevan. | TODO | Belum ada. |
| A-013 | Shell aplikasi | Activity edge-to-edge, navigasi adaptif, Predictive Back, dan layar jujur ketika mesin absent tersedia dengan tes relevan. | TODO | Belum ada. |
| A-014 | Walking skeleton E2E | Alur sample → metode → Run → hasil diuji dengan fake hanya di source set tes; empat workspace dapat dinavigasi dengan konten nyata. | TODO | Belum ada. |
| A-015 | Data Studio: grid | Grid tervirtualisasi memakai paging berjendela dengan header/kolom tersemat dan uji dataset besar. | TODO | Belum ada. |
| A-016 | Data Studio: inspector | `ModalBottomSheet` menampilkan profil, sparkline, missing, dan pengubahan Measure melalui gateway. | TODO | Belum ada. |
| A-017 | Data Studio: operasi | Compute/Recode/Filter/Split/Weight/labels/user-missing serta Undo/Redo terhubung ke `datasetApply`/`datasetUndo`/`datasetRedo` dan diuji. | TODO | Belum ada. |
| A-018 | Data Studio: I/O | Impor SAF, ekspor format kontrak, dan sample satu ketuk berfungsi serta diuji. | TODO | Belum ada. |
| A-019 | Analyze: katalog | Katalog generik mendukung pencarian, grup, status `planned` nonaktif, dan badge `priority`, dengan tes. | TODO | Belum ada. |
| A-020 | Analyze: pemetaan & opsi | Sheet variabel dan form opsi dirender generik dari katalog; Guided/Expert mengikuti metadata serta diuji. | TODO | Belum ada. |
| A-021 | Analyze: Guard, profil, Run | Validasi sebelum Run, chip perbaikan, profil, progres nyata, dan cancel terhubung ke gateway serta diuji. | TODO | Belum ada. |
| A-022 | Analyze: Script Console | Console `.do`/`.sps`/`.prg`, snippet bar, dan `runScript` berfungsi serta diuji. | TODO | Belum ada. |
| A-023 | Output: kartu & tabel | Kartu editorial dapat dilipat/dibandingkan dan tabel APA memakai angka `tnum`, dengan tes rendering/logika. | TODO | Belum ada. |
| A-024 | Output: referensi metode | Referensi menampilkan `why_id`/`why_en` dan DOI yang dapat diketuk, dengan tes. | TODO | Belum ada. |
| A-025 | Output: kerangka grafik | Renderer `line`/`band`/`points`/`bars`/`step`, crosshair tooltip, dan fallback `generic` tersedia dengan tes. | TODO | Belum ada. |
| A-026 | Output: grafik khusus | Seluruh `chart_kind` pada B.5 butir 4 dirender melalui renderer yang sesuai dan diuji. | TODO | Belum ada. |
| A-027 | Output: ekspor | Ekspor tabel melalui gateway serta penulis SVG dan PNG HD milik APP berfungsi dan diuji. | TODO | Belum ada. |
| A-028 | Canvas: dasar | Pan/zoom, dot-grid, konstruk, dan panah berfungsi dengan tes logika/UI relevan. | TODO | Belum ada. |
| A-029 | Canvas: konstruk lanjut | Mode konstruk, Higher-Order, Bezier, moderasi, dan Auto-Layout menghasilkan model A.7.3 serta diuji. | TODO | Belum ada. |
| A-030 | Canvas: hasil & persistensi | Badge hasil, penanda perhatian, impor model, simpan/buka proyek, auto-save, dan Undo/Redo lokal berfungsi serta diuji. | TODO | Belum ada. |
| A-031 | Verifikasi 6 hukum UX | Setiap hukum B.4 memiliki tes, termasuk alur tiga ketukan ke hasil pertama. | TODO | Belum ada. |
| A-032 | Haptik, a11y, lokalisasi | Haptik, TalkBack, skala font, sumber dwibahasa, target sentuh, dan AMOLED diverifikasi dengan tes/pemeriksaan relevan. | TODO | Belum ada. |
| A-033 | Tablet/DeX | Split-pane, navigation rail, dan perubahan ukuran layar diuji. | TODO | Belum ada. |
| A-034 | Performa & ukuran | Grid 100.000 × 30, grafik 5.000 titik, ukuran APK, dan profil memori diukur dengan hasil jujur. | TODO | Belum ada. |
| A-035 | Tes UI end-to-end | Tes Compose UI/Robolectric mencakup navigasi dan alur utama; tidak ada tes dilewati atau teks terpotong yang diketahui. | TODO | Belum ada. |
| A-036 | Audit lisensi & kebersihan | Dependensi permisif, tidak ada kode mati/pola terlarang, dan audit A.12 terdokumentasi. | TODO | Belum ada. |
| A-037 | Integrasi mesin nyata | Bila `engine-bridge` tersedia di `main`, alur nyata dijalankan dan hasil dicatat; bila tidak tersedia setelah siklus mutu yang disyaratkan, status dan bukti eksternal dicatat jujur. | TODO | Belum ada. |
| A-038 | Completion Audit putaran 1 | Seluruh prompt diaudit terhadap bukti; temuan ditambahkan sebagai tugas serial dan diperbaiki sesuai urutan. | TODO | Belum ada. |
| A-039 | Completion Audit putaran 2 | Audit penuh kedua dilakukan setelah temuan putaran pertama ditangani; hasil dan bukti dicatat. | TODO | Belum ada. |
| A-040 | `FINAL_REPORT.md` | Laporan akhir memuat ringkasan, tabel DoD → bukti, hambatan eksternal, Issue lintas-agen, dan keterbatasan manusia sesuai A.3.5. | TODO | Belum ada. |

## Catatan A-037

A-037 tetap berada setelah A-036 karena eksekusi serial. Keberadaan bridge diperiksa pada setiap batas tugas tanpa memulai A-037 lebih awal. Bila bridge belum tersedia saat gilirannya tiba, siklus perbaikan mutu A-036.x dijalankan sesuai master prompt sebelum status akhir ditentukan.
