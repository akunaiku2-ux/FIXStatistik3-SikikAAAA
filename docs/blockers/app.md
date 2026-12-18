# BLOCKERS AGEN APP

## B-APP-001 — Runner Android dan administrasi Actions belum tersedia

- Status: Terbuka; tidak menghentikan dokumentasi atau tugas yang dapat memakai pengecualian bootstrap A.3.3 butir 11.
- Issue lintas-agen: https://github.com/akunaiku2-ux/FIXStatistik3-SikikAAAA/issues/5
- Terdeteksi: 2026-12-18 pada A-001.

### Bukti

1. `java`, `javac`, `gradle`, `sdkmanager`, `adb`, dan `emulator` tidak ditemukan di sandbox APP; variabel `JAVA_HOME`, `ANDROID_HOME`, dan `ANDROID_SDK_ROOT` tidak terpasang.
2. `gh workflow list --all` tidak menampilkan workflow; `origin/main` belum memuat `.github/`.
3. `gh api repos/akunaiku2-ux/FIXStatistik3-SikikAAAA/actions/permissions` menghasilkan HTTP 403 `Resource not accessible by integration`.
4. `gh auth status` berhasil sebagai `akunaiku2-ux`; HTTPS push, PR #2, squash merge, pembuatan label, dan Issue #5 berhasil. Jadi hambatan bukan seluruh akses GitHub, melainkan runner/workflow dan izin endpoint administrasi Actions.

### Pendekatan yang sudah dicoba

- Memakai autentikasi `gh` dan HTTPS yang telah dikonfigurasi; push dan merge terbukti berhasil.
- Membaca kapabilitas repositori melalui `gh api`; metadata repositori melaporkan izin admin/maintain/push, tetapi endpoint Actions tetap menolak akses.
- Membuat label `for:app`, `for:core`, dan `for:platform` secara idempoten serta Issue #5 untuk PLATFORM.
- Mencari jalur verifikasi resmi melalui metadata Maven/Google dan dokumentasi Android/Gradle; hasilnya dicatat di ADR-0001.

### Dampak dan batas

Tidak ada build, tes, lint, emulator, atau APK yang boleh diklaim lulus berdasarkan sandbox saat ini. SSH atau kredensial alternatif tidak akan mengubah izin API Actions pada identitas yang sama dan tidak digunakan untuk mengelilingi pembatasan akses. Koneksi GitHub perlu diperiksa/dihubungkan ulang di Arena bila izin administrasi Actions memang diperlukan.

### Kondisi penyelesaian

PLATFORM menyediakan `ci-android` dan `dev-android`, runner memiliki JDK 17 serta SDK untuk compileSdk 37.1/targetSdk 37, dan workflow dapat dibaca melalui `gh run`. APP akan mencoba kembali pada setiap batas tugas. Selama belum tersedia, bukti sandbox hanya dicatat sebagai pemeriksaan sementara sesuai pengecualian bootstrap, bukan bukti akhir CI.

## B-APP-002 — Kebijakan Markdown lint repositori belum ditetapkan

- Status: `BLOCKED_EXTERNAL` untuk penutupan penuh A-009.1.
- Issue lintas-agen: [Issue #39][i39]; Issue #35 tetap terbuka.
- Terdeteksi: 2026-12-18 pada A-009.1.

### B-APP-002: Bukti

1. Baseline `67a6046` memakai `markdownlint-cli 0.50.1` menghasilkan 2.433
   temuan pada 26 file; 1.586 di antaranya berada pada jalur APP.
2. Snapshot PR #28 yang diperiksa masih menerapkan aturan default pada prompt
   verbatim dan riwayat JOURNAL append-only tanpa konfigurasi pengecualian.
3. Empat temuan MD024 pada studi Orion ditangani melalui enam heading unik.
   MD013, MD034, dan MD060 menunggu kebijakan gaya repositori.

### B-APP-002: Pendekatan yang sudah dicoba

1. Mereproduksi lint default dan memetakan seluruh temuan per path/rule.
2. Memeriksa beberapa revisi PR #28 serta konfigurasi yang tersedia.
3. Menjalankan `--fix` pada salinan; 52 temuan sampel selesai tetapi 104 MD013
   tersisa, sehingga reformat otomatis tidak cukup.
4. Menjalankan scoped lint dan membuktikan perbaikan heading pada salinan.
5. Menguji alternatif `MD024.siblings_only=true` tanpa memasangnya di repo.
6. Menguji ignore file eksternal untuk prompt/JOURNAL; mekanisme ini berhasil
   melindungi byte tersebut tetapi membutuhkan perubahan milik PLATFORM.

### B-APP-002: Dampak dan batas

APP tidak dapat mengonfirmasi kebijakan lint repositori atau membuat job
Markdown PR #28 hijau sendiri tanpa mengubah file terlarang. Tidak ada reformat
massal, perubahan prompt, penulisan ulang JOURNAL lama, atau klaim lint penuh.
A-010 tetap TODO sampai status blocker ini dicatat melalui PR serial.

### B-APP-002: Kondisi penyelesaian

PLATFORM menetapkan kebijakan untuk prompt verbatim, JOURNAL append-only,
MD013/MD034/MD060, dan MD024; perubahan ter-merge ke `main`; APP mengulang
pemeriksaan yang berlaku dan menautkan bukti pada Issue #35 serta A-009.1.

[i39]: https://github.com/akunaiku2-ux/FIXStatistik3-SikikAAAA/issues/39
