# Hambatan PLATFORM

## Akses pengaturan Actions dan proteksi branch

Pada 2026-12-18,
`gh api repos/akunaiku2-ux/FIXStatistik3-SikikAAAA/actions/permissions` dan
`gh api repos/akunaiku2-ux/FIXStatistik3-SikikAAAA/branches/main/protection`
masing-masing menghasilkan HTTP 403 `Resource not accessible by integration`.
Pembacaan daftar run Actions berhasil dan menunjukkan nol run.
Pembuatan/eksekusi workflow dan akses pengaturan belum dibuktikan. Ini adalah
observasi akses, bukan penetapan `BLOCKED_EXTERNAL`; verifikasi ulang saat
diperlukan.

## Pengaturan repositori

Pada 2026-12-18, `gh api -X PATCH repos/akunaiku2-ux/FIXStatistik3-SikikAAAA`
untuk squash-only dan auto-merge menghasilkan HTTP 403
`Resource not accessible by integration`. Pembacaan pengaturan menunjukkan
squash, merge commit dan rebase diizinkan; auto-merge dan penghapusan branch
otomatis tidak aktif; Issues aktif. Pembuatan delapan label berhasil.
Penghapusan otomatis branch tidak dicoba karena branch sesi Arena harus tetap
dipertahankan. Ini belum ditetapkan sebagai `BLOCKED_EXTERNAL`.

### Percobaan lanjutan pada 2026-12-18

- `gh repo edit ... --enable-auto-merge`: HTTP 403. PATCH REST gabungan, PATCH
  hanya `allow_auto_merge`, dan PATCH hanya metode merge juga menghasilkan 403;
  ini adalah variasi API/CLI, bukan bukti lima pendekatan independen.
- Introspeksi skema GraphQL `UpdateRepositoryInput` tidak memperlihatkan field
  konfigurasi metode merge atau auto-merge, sehingga mutasi tersebut bukan
  alternatif untuk pengaturan ini.
- PUT pengaturan Actions juga menghasilkan 403. Actions sendiri telah berjalan:
  [run main](https://github.com/akunaiku2-ux/FIXStatistik3-SikikAAAA/actions/runs/50294051872).
  Catatan sebelumnya bahwa eksekusi belum dibuktikan adalah kondisi historis,
  bukan status saat ini.

- Respons PATCH dengan header menampilkan
  `X-Accepted-Github-Permissions: administration=write`, sedangkan GraphQL
  melaporkan hak akun `ADMIN` dan `viewerCanAdminister=true`. Ini membedakan
  peran akun dari hak instalasi token; mengganti metode CLI tidak membuktikan
  izin instalasi berubah.

### P-003: riwayat upaya pengaturan administratif

Bagian yang belum terpenuhi: squash-only dan auto-merge tingkat repo. Actions
dan PR biasa tetap dapat berjalan. Pada 2026-12-18 upaya/alternatif yang
diperiksa adalah:

1. PATCH REST pengaturan repo, baik gabungan maupun satu field: HTTP 403;
    respons mensyaratkan `administration=write`.
2. `gh repo edit --enable-auto-merge`: HTTP 403. Ini memakai backend REST yang
    sama, bukan izin independen.
3. Mutasi GraphQL `updateRepository`: introspeksi `UpdateRepositoryInput`
    menunjukkan tidak ada field metode merge atau auto-merge, sehingga jalur ini
    tidak mendukung perubahan yang dibutuhkan.
4. Kredensial alternatif lingkungan: `GH_TOKEN` dan `GITHUB_TOKEN` identik;
    `gh auth status` menunjukkan satu sesi. Tidak ada token kedua yang dapat
    dicoba tanpa meminta rahasia.
5. Pengganti aturan server: percobaan membuat ruleset branch nonaktif dengan
    metode squash saja ditolak HTTP 403. Tidak ada ruleset probe yang dibuat.
6. Mitigasi prosedural: PLATFORM dapat memilih `gh pr merge <nomor> --squash`
    secara manual; ini berhasil pada PR #13 dan #15, tetapi tidak menegakkan
    kebijakan global dan bukan auto-merge.

Autentikasi GitHub berhasil; hak instalasi yang dibutuhkan untuk pengaturan
tampaknya tidak diberikan meskipun akun berperan ADMIN. Periksa ulang di setiap
batas tugas. Penghapusan branch otomatis tidak diaktifkan: branch sesi Arena
harus tetap dipakai dan tidak boleh dihapus; hal ini terpisah dari HTTP 403.
Jangan menandai bagian ini berhasil tanpa membaca ulang pengaturan yang benar.

### Tinjauan ulang P-003

Pada pemeriksaan ulang, repo masih mengizinkan merge commit dan rebase,
`allow_auto_merge=false`, dan belum memiliki ruleset atau proteksi `main`.
Peran akun tetap tidak sama dengan izin `administration=write` pada instalasi.
Status `BLOCKED_EXTERNAL` yang dulu dicatat ditarik kembali: lima pendekatan
independen yang memenuhi A.3.2 belum dibuktikan. P-003 kembali IN_PROGRESS.

Dokumentasi GitHub pada revisi
[`67e59d0`](https://github.com/github/docs/blob/67e59d083ce542367918235e66829d58efb26b1c/content/repositories/configuring-branches-and-merges-in-your-repository/configuring-pull-request-merges/managing-auto-merge-for-pull-requests-in-your-repository.md)
menyebut merge queue dapat mengaktifkan alur merge ketika pengaturan auto-merge
repo nonaktif. Ini bukan bukti bahwa pengaturan repo telah diaktifkan: queue
memerlukan aturan server yang tidak ada, dan percobaan ruleset sebelumnya 403.
Instruksi lingkungan juga melarang `--auto`; karena itu queue tidak dicoba
sebagai cara menghindari pembatasan. Ini penelitian alternatif, bukan bukti
satu dari lima upaya sukses atau gagal yang independen.
