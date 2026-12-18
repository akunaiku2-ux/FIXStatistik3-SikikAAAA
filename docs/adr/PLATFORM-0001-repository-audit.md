# ADR PLATFORM-0001: audit awal repositori dan strategi CI

Tanggal: 2026-12-18
Status: diusulkan

## Konteks dan bukti

Pada `main` commit `f28c36921b7e8d1482f964306ce596e7a404baa2`, `git ls-tree -r --name-only origin/main` menunjukkan hanya `LICENSE` dan dokumen bootstrap tiga agen. Tidak ada workflow, manifest Cargo atau Gradle, dan tidak ada kode R. Daftar workflow dan Issue dari `gh` kosong. Audit perlu diulang pada batas tugas karena agen lain bekerja bersamaan.

`gh api repos/akunaiku2-ux/FIXStatistik3-SikikAAAA` melaporkan repo publik, default `main`, Issue aktif, lisensi GPL-3.0 dan hak repo admin, maintain, pull, push, triage. Push branch dan pembuatan serta merge PR berhasil dibuktikan oleh PR [#3](https://github.com/akunaiku2-ux/FIXStatistik3-SikikAAAA/pull/3). Pembacaan daftar Issue, label, workflow dan run Actions berhasil, tetapi izin membuat Issue/label dan menjalankan workflow belum dibuktikan. Endpoint pengaturan Actions mengembalikan 403; status pengaturan tidak disimpulkan dari hasil itu. Rinciannya ada di `docs/blockers/platform.md`.

Sandbox menyediakan Python 3; pemeriksaan PATH tidak menemukan cargo, rustc, java, gradle, R atau Rscript. Sesuai Charter, build dan tes didelegasikan ke Actions, bukan dijalankan di sandbox.

## Keputusan

Gunakan runner standar Linux dan hindari runner berbayar/besar. Untuk repo publik, beban kuota runner standar berbeda dari repo privat; jika visibilitas berubah, tinjau ulang strategi. Tambahkan cache hanya untuk teknologi yang sudah ada dan digunakan, dan hindari cache ganda. Saat workflow ditambahkan, pisahkan PR dari push main, atur concurrency dan timeout, minimalkan izin, dan pilih path filter sesuai dependensi aktual. Jangan berpura-pura menjalankan pekerjaan untuk komponen yang belum ada.

## Konsekuensi

P-002 harus mengaudit ulang `main` dan membuat PR optimasi berdasarkan workflow yang benar-benar ada; repo awal belum memiliki workflow untuk dioptimasi. Aktivasi Actions perlu dibuktikan dengan run nyata setelah workflow tersedia. Lisensi yang sudah ada harus dipertimbangkan secara terpisah pada P-003; audit ini tidak mengubahnya.
