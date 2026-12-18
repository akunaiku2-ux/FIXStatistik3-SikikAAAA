# Kebijakan lint Markdown

Pembaca: kontributor ketiga agen yang memperbaiki dokumentasi dan CI.

## Aturan dokumen

Semua Markdown terlacak diperiksa menggunakan aturan bawaan markdownlint.
Panjang baris prosa maksimum 80 karakter (MD013); tabel dan blok kode tidak
memiliki batas panjang karena pembungkusan dapat merusak struktur atau perintah.
Tautan telanjang (MD034), format tabel (MD060), dan judul ganda (MD024) tetap
wajib diperbaiki. Judul yang berbeda dan menyebut bagian masing-masing dapat
menyelesaikan MD024. Tautan diperiksa juga oleh lychee lokal dan online.

## Input verbatim dan riwayat

`docs/agents/{core,app,platform}/MASTER_PROMPT.md` adalah salinan input verbatim.
Linter gaya tidak mengubah atau menilai format input tersebut; pemeriksaan lain
seperti secret, ukuran, dan tautan tetap berlaku. Perubahan input tidak boleh
menyimpang dari sumber yang harus dipertahankan.

`docs/progress/{core,app,platform}/JOURNAL.md` bersifat append-only. Pemeriksa
membandingkan isi dengan commit dasar PR atau push: perubahan atau penghapusan
teks lama gagal, dan temuan lint pada baris tambahan juga gagal. Temuan lama
pada sejarah yang tidak bisa diubah dihitung dan dilaporkan, bukan diklaim
sudah diperbaiki. File baru diperiksa dari awal.

PR #28 membawa jurnal PLATFORM yang telah ditulis sebelum kebijakan ini ada.
Checkpoint adalah isi jurnal pada commit `74fa73a56807f94c7285b09fd9c6d6cfdc6293e4`.
Pemeriksa memverifikasi panjang 31.300 byte dan SHA-256 dari awalan jurnal,
serta memastikan bahwa awalan tersebut melanjutkan base tanpa perubahan.
Ketika base sudah memuat checkpoint, base biasa berlaku. Ini juga bekerja pada
push pertama setelah squash merge tanpa bergantung pada leluhur commit PR.

## Status

Pemeriksaan masih dikembangkan di PR #28. Temuan lint pada dokumen APP dan
CORE dilacak dalam Issue #35, #36, dan #47. Laporan tersebut bukan bukti bahwa
seluruh repo sudah lulus lint; lihat run Actions PR untuk status saat ini.
