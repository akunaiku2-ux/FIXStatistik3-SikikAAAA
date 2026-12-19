# Kebijakan lint Markdown

Pembaca: kontributor tiga agen yang memperbaiki dokumentasi dan CI.

## Aturan dokumen

`markdownlint` memeriksa semua berkas Markdown terlacak pada base dan head.
MD013 membatasi prosa hingga 80 karakter; tabel dan blok kode dikecualikan.
Tautan telanjang (MD034), format tabel (MD060), dan judul ganda (MD024)
tetap aktif. Judul yang unik dan menyebut bagian dapat menyelesaikan MD024.

Temuan pada base dihitung sebagai baseline, bukan dianggap sudah diperbaiki.
CI melaporkan jumlah temuan yang tetap ada tetapi hanya gagal pada temuan baru
atau tambahan temuan yang sama. Baseline dibandingkan per berkas, aturan, teks
baris, konteks, dan jumlah kemunculan; baris baru yang mengulang pelanggaran
tetap dihitung sebagai temuan baru.

## Input verbatim dan riwayat

`docs/agents/{core,app,platform}/MASTER_PROMPT.md` adalah input verbatim.
`docs/CHARTER.md` juga merupakan salinan Bagian A yang harus identik byte demi
byte dengan ketiga prompt. Dokumen verbatim ini dikecualikan hanya dari lint
gaya; pemeriksaan secret, ukuran, dan tautan tetap mencakupnya. `.editorconfig`
meniadakan aturan indentasi hanya untuk berkas verbatim tersebut; encoding UTF-8
dan line ending tetap berlaku. Tes repo-quality membandingkan Charter dengan
semua sumber agar pengecualian tidak menyembunyikan divergensi.

`docs/progress/{core,app,platform}/JOURNAL.md` bersifat append-only. Pemeriksa
memastikan bahwa isi base menjadi prefiks tanpa perubahan pada head; penyuntingan
atau penghapusan sejarah gagal. Lint sejarah lama tidak dipaksa diperbaiki,
tetapi setiap baris tambahan diperiksa sendiri dan temuan baru gagal.

Jurnal PLATFORM pra-kebijakan memiliki checkpoint 31.300 byte dengan SHA-256
`e99ecaa2e0515d041c34a0627adae11a151727731832759b2c797be9a0526c95`. Bila base
lebih pendek, snapshot itu memperpanjang baseline hanya jika prefix head cocok
byte-for-byte. Jika base sendiri sudah menjadi prefix head tetapi digest berbeda,
isi base tetap menjadi baseline yang sah. Jika base bukan prefix head, pemeriksaan
gagal; snapshot tidak mengatasi divergensi itu. Setelah base memuat checkpoint,
isi base normal dipakai.

## Cakupan pemeriksaan lain

EditorConfig memeriksa berkas yang berubah terhadap base, sehingga temuan lama
pada berkas milik CORE/APP tidak memblokir perubahan PLATFORM. Pemeriksa typo,
parser YAML/JSON, dan pemeriksa tautan lokal/eksternal bekerja pada isi terlacak;
ketiganya memakai versi atau checksum yang dikunci di workflow.

Temuan lama tetap terlihat dalam ringkasan dan menjadi tanggung jawab pemilik
berkas; PLATFORM tidak memformat ulang dokumen agen lain. Hasil CI bukan klaim
bahwa seluruh baseline lama sudah bersih.
