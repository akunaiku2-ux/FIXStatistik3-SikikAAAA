# Batas kepercayaan penjaga kepemilikan

Pembaca: agen dan pemelihara yang meninjau CI dan batas hak tulis.

## Desain

Pada `pull_request`, job ownership dan quality menguji checkout head sebagai
kode tidak tepercaya, tanpa secret dan dengan `contents: read`. Job bayangan
`trusted-ownership` juga mengambil commit base dari event, mengambil ref PR
`refs/pull/<nomor>/head` sebagai objek Git, memastikan SHA cocok, lalu
menjalankan skrip dan aturan ownership dari base. Head hanya dibaca sebagai
data: path dan trailer diperiksa pada event ini; subjek commit serta judul PR
diperiksa dari base pada event target setelah kebijakan tersedia di `main`.

Setelah workflow tersedia di `main`, `pull_request_target` memuat definisi
workflow dari base. Hanya job `trusted-ownership` berjalan pada event tersebut;
job itu memvalidasi ownership, subjek commit, dan judul PR memakai skrip dari
base. Job yang memeriksa atau menjalankan kode PR tidak berjalan pada event
target. Token workflow berizin `contents: read`; tidak ada secret yang
diperlukan atau diberikan.

## Bukti dan batas

Tes unit pada PR memalsukan riwayat Git: perubahan CORE yang sah diterima,
sedangkan head yang melonggarkan aturan dan mengubah skrip gagal saat diperiksa
dengan guard base. Tes ini tidak sama dengan event GitHub `pull_request_target`
yang nyata. PR implementasi saat ini masih berjalan sebagai `pull_request`,
karena workflow target belum ada pada base sebelum merge.

Issue #48 tetap terbuka sampai event target nyata dan kasus head berbahaya
terbukti setelah merge. Job hijau bukan bukti bahwa proteksi branch diwajibkan
oleh pengaturan server; akses pengaturan administratif masih diblokir. Tidak
ada klaim bahwa merge manual dilindungi aturan server.

Tiga commit `style(platform)` dan dua subjek dengan `Indonesian` berhuruf
besar pada riwayat PR #28, serta satu subjek lama dengan `PR` berhuruf besar
pada branch aktif, tetap tercatat apa adanya. Allow-list berisi enam pasangan
SHA/subjek tetap yang merujuk Issue #50. Subjek baru harus memakai type/scope
yang diizinkan dan huruf kecil; riwayat tidak ditulis ulang.
