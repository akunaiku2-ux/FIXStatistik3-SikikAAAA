# Hambatan PLATFORM

## Akses pengaturan Actions dan proteksi branch

Pada 2026-12-18, `gh api repos/akunaiku2-ux/FIXStatistik3-SikikAAAA/actions/permissions` dan `gh api repos/akunaiku2-ux/FIXStatistik3-SikikAAAA/branches/main/protection` masing-masing menghasilkan HTTP 403 `Resource not accessible by integration`. Pembacaan daftar run Actions berhasil dan menunjukkan nol run. Pembuatan/eksekusi workflow dan akses pengaturan belum dibuktikan. Ini adalah observasi akses, bukan penetapan `BLOCKED_EXTERNAL`; verifikasi ulang saat diperlukan.

## Pengaturan repositori

Pada 2026-12-18, `gh api -X PATCH repos/akunaiku2-ux/FIXStatistik3-SikikAAAA` untuk squash-only dan auto-merge menghasilkan HTTP 403 `Resource not accessible by integration`. Pembacaan pengaturan menunjukkan squash, merge commit dan rebase diizinkan; auto-merge dan penghapusan branch otomatis tidak aktif; Issues aktif. Pembuatan delapan label berhasil. Penghapusan otomatis branch tidak dicoba karena branch sesi Arena harus tetap dipertahankan. Ini belum ditetapkan sebagai `BLOCKED_EXTERNAL`.

### Percobaan lanjutan pada 2026-12-18

- `gh repo edit ... --enable-auto-merge`: HTTP 403. PATCH REST gabungan, PATCH hanya `allow_auto_merge`, dan PATCH hanya metode merge juga menghasilkan 403; ini adalah variasi API/CLI, bukan bukti lima pendekatan independen.
- Introspeksi skema GraphQL `UpdateRepositoryInput` tidak memperlihatkan field konfigurasi metode merge atau auto-merge, sehingga mutasi tersebut bukan alternatif untuk pengaturan ini.
- PUT pengaturan Actions juga menghasilkan 403. Actions sendiri telah berjalan: [run main](https://github.com/akunaiku2-ux/FIXStatistik3-SikikAAAA/actions/runs/50294051872). Catatan sebelumnya bahwa eksekusi belum dibuktikan adalah kondisi historis, bukan status saat ini.

- Respons PATCH dengan header menampilkan `X-Accepted-Github-Permissions: administration=write`, sedangkan GraphQL melaporkan hak akun `ADMIN` dan `viewerCanAdminister=true`. Ini membedakan peran akun dari hak instalasi token; mengganti metode CLI tidak membuktikan izin instalasi berubah.

### Riwayat P-003 pada 2026-12-18 (belum memenuhi hitungan A.3.2)

Bagian yang belum terpenuhi adalah squash-only dan auto-merge tingkat repo. Actions dan PR biasa tetap dapat berjalan. Daftar historis berikut mencatat probe 2026-12-18; variasi REST/CLI dan kredensial identik tidak dihitung sebagai pendekatan independen:

1. PATCH REST pengaturan repo, baik gabungan maupun satu field: HTTP 403; respons mensyaratkan `administration=write`.
2. `gh repo edit --enable-auto-merge`: HTTP 403. Ini memakai backend REST yang sama, bukan izin independen.
3. Mutasi GraphQL `updateRepository`: introspeksi `UpdateRepositoryInput` menunjukkan tidak ada field metode merge atau auto-merge, sehingga jalur ini tidak mendukung perubahan yang dibutuhkan.
4. Kredensial alternatif lingkungan: `GH_TOKEN` dan `GITHUB_TOKEN` identik; `gh auth status` menunjukkan satu sesi. Tidak ada token kedua yang dapat dicoba tanpa meminta rahasia.
5. Pengganti aturan server: percobaan membuat ruleset branch nonaktif dengan metode squash saja ditolak HTTP 403. Tidak ada ruleset probe yang dibuat.
6. Mitigasi prosedural: PLATFORM dapat memilih `gh pr merge <nomor> --squash` secara manual; ini berhasil pada PR #13 dan #15, tetapi tidak menegakkan kebijakan global dan bukan auto-merge.

Autentikasi GitHub berhasil; hak instalasi yang dibutuhkan untuk pengaturan tampaknya tidak diberikan meskipun akun berperan ADMIN. Periksa ulang di setiap batas tugas. Penghapusan branch otomatis tidak diaktifkan: branch sesi Arena harus tetap dipakai dan tidak boleh dihapus; hal ini terpisah dari HTTP 403. Disposisi historis ini belum memenuhi hitungan lima pendekatan independen; gunakan audit 2026-12-19 di bawah untuk status terkini.

## P-003 — audit ulang 2026-12-19 (Issue #49)

### Keadaan yang teramati

`gh repo view` melaporkan repo publik, pemilik akun `akunaiku2-ux` (bukan
organisasi), `viewerPermission=ADMIN`, `viewerCanAdminister=true`, squash
aktif, merge commit dan rebase aktif, serta auto-delete branch nonaktif.
Respons metadata REST juga menunjukkan `permissions.admin=true`; nilai itu
adalah hak akun, bukan bukti bahwa token integrasi memiliki hak admin.

`gh auth status` mengonfirmasi akun yang sama dan Git HTTPS. Variabel
`GH_TOKEN` dan `GITHUB_TOKEN` tersedia tetapi sama nilainya (hanya kesamaan
yang diperiksa; rahasia tidak dicetak). Tidak ada token alternatif atau
kunci GitHub App di lingkungan. Respons endpoint write mengembalikan
`X-Accepted-Github-Permissions: administration=write`, sedangkan token
memiliki `X-OAuth-Scopes` kosong dan menerima HTTP 403
`Resource not accessible by integration`.

### Lima pendekatan berbeda yang dinilai

Lima pendekatan di bawah ini masing-masing memakai jalur pengaturan,
protokol, mekanisme kebijakan, atau prosedur operasional yang berbeda.
Hitungan ini bukan lima variasi perintah untuk backend yang sama:

1. **Ubah pengaturan repo melalui REST langsung.**
   `gh api -X PATCH repos/akunaiku2-ux/FIXStatistik3-SikikAAAA` dengan
   `allow_squash_merge=true`, `allow_merge_commit=false`,
   `allow_rebase_merge=false`, dan `allow_auto_merge=true` menghasilkan
   HTTP 403; respons meminta `administration=write`. Ini satu-satunya jalur
   langsung yang dicoba untuk mengubah flag global.
2. **Gunakan GraphQL sebagai API alternatif.**
   Introspeksi `UpdateRepositoryInput` mengonfirmasi tidak ada field metode
   merge atau auto-merge. GraphQL dapat membaca nilai
   `mergeCommitAllowed`, `rebaseMergeAllowed`, dan `squashMergeAllowed`,
   tetapi skema tidak menawarkan mutasi setelan yang diminta.
3. **Tegakkan kebijakan melalui classic branch protection.**
   Probe non-mutating `PUT repos/.../branches/main/protection` dengan body
   tidak valid menghasilkan HTTP 403; tidak ada proteksi yang tersimpan.
   Jalur ini mengatur aturan branch, bukan flag global metode merge atau
   auto-merge, sehingga tidak setara dengan hasil P-003 meskipun izin tersedia.
4. **Tegakkan kebijakan melalui repository rulesets.**
   Daftar ruleset repo kosong. Upaya `POST` membuat ruleset berstatus
   `disabled` menghasilkan HTTP 403 dan tidak membuat objek. Ruleset adalah
   permukaan kebijakan berbeda, tetapi tidak mengubah flag merge/auto-merge
   tingkat repo yang diminta.
5. **Pilih squash secara prosedural pada setiap PR.**
   `gh pr merge <nomor> --squash` berhasil untuk PR #55, #56, dan #57.
   Ini memastikan squash untuk PR tersebut, tetapi tidak mengubah default
   repo, menonaktifkan merge/rebase, atau menyediakan auto-merge.

Probe tambahan terhadap jalur administrasi Actions juga memberi HTTP 403:
`GET repos/.../actions/permissions/workflow` dan `PUT
repos/.../actions/permissions`. Probe ini menegaskan keterbatasan izin token,
namun tidak dihitung sebagai pendekatan keenam karena tidak mengatur metode
merge. `gh repo edit` dan PATCH REST satu-field memakai backend yang sama;
`GH_TOKEN` dan `GITHUB_TOKEN` identik dan bukan kredensial terpisah. Tak satu
pun variasi itu dihitung tambahan.

### Mitigasi dan batasan

`gh pr merge <nomor> --squash` berhasil untuk PR #55, #56, dan #57. Ini
memastikan metode merge untuk PR yang dikelola PLATFORM, tetapi tidak
mengubah pengaturan global atau mengaktifkan auto-merge. Penghapusan branch
otomatis sengaja tidak diaktifkan: branch sesi Arena
`arena/80508784-fixstatistik3-sikikaaaa` wajib dipertahankan menurut aturan
Arena.

Nilai setelah probe tetap `allow_squash_merge=true`,
`allow_merge_commit=true`, `allow_rebase_merge=true`,
`allow_auto_merge=false`, `delete_branch_on_merge=false`. Tidak ada aturan
atau settings yang diubah oleh probe.

### Disposisi

Lima pendekatan berbeda telah dinilai; satu-satunya token yang tersedia
kekurangan `administration=write`. Membuat workflow baru dengan hak
`administration: write` hanya untuk menghindari batas integrasi akan
menciptakan jalur istimewa yang tidak dapat diaudit atau dibatasi dengan
aman dari konfigurasi Actions yang tidak dapat dibaca. Tidak dibuat workflow
istimewa dan tidak diminta kredensial. P-003 tetap `BLOCKED_EXTERNAL` untuk
pengaturan global squash-only dan auto-merge; periksa ulang pada batas tugas.
Pengaturan auto-delete dikecualikan selama branch sesi harus tetap hidup.
