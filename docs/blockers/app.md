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
