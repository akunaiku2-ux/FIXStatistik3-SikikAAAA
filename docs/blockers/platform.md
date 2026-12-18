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
