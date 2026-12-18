# Batas kepercayaan penjaga kepemilikan

Pembaca: agen dan pemelihara yang meninjau CI serta hak tulis jalur.

## Desain

Job `ownership` pada event `pull_request` menguji perubahan guard di head PR.
Job `trusted-ownership` juga berjalan pada event PR sebagai shadow test. Ia
checkout commit base yang dikirim event, memastikan SHA cocok, mengambil objek
Git commit head, dan menjalankan skrip serta aturan dari checkout base. Commit
head dipakai sebagai data untuk `git diff` dan pembacaan pesan commit; isi head
bukan perintah, skrip, atau dependensi yang dieksekusi pada job terpercaya.

Setelah workflow ini berada di `main`, `pull_request_target` memuat definisi
workflow dari base. Hanya job `trusted-ownership` yang berjalan pada event itu;
job tersebut juga memvalidasi judul menggunakan skrip dari base. Job yang
memeriksa atau mengeksekusi kode PR hanya berjalan pada event biasa.
Izin workflow hanya `contents: read`. Branch yang tidak terdaftar sebagai agen
bebas menurut B.5; ini bukan autentikasi identitas manusia atau agen.

## Bukti dan batas

[Run 50367323389](https://github.com/akunaiku2-ux/FIXStatistik3-SikikAAAA/actions/runs/50367323389)
menjalankan tes Git terisolasi: perubahan CORE sah diterima. Simulasi perubahan
APP mengganti aturan dan skrip head; skrip head sintetis mengembalikan sukses,
sedangkan guard dengan skrip dan aturan base menolaknya.
[Run 50359495535](https://github.com/akunaiku2-ux/FIXStatistik3-SikikAAAA/actions/runs/50359495535)
menunjukkan shadow job `trusted-ownership` lolos pada PR #28. Ini **belum**
menguji event `pull_request_target` sebenarnya atau membuktikan bahwa check
menjadi syarat merge server. Keduanya perlu verifikasi setelah merge; akses
pengaturan administratif masih mengembalikan 403 (lihat Issue #48 dan #49).
Penggabungan manual tanpa proteksi server tidak dapat dianggap terjaga otomatis.
