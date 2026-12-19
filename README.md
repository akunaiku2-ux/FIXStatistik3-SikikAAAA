# StatForge

StatForge adalah proyek aplikasi Android native untuk analisis statistik,
ekonometrika, inferensi kausal, dan pemodelan persamaan struktural. Tujuan
produk dan kontrak bersama ketiga agen dijelaskan dalam
[`docs/CHARTER.md`](docs/CHARTER.md). Sasaran arsitekturnya adalah mesin
komputasi Pure Rust, jembatan UniFFI, dan antarmuka Android Kotlin; sasaran itu
tidak berarti semua komponen atau metode sudah tersedia.

## Status nyata

Status tugas dan bukti terbaru dirangkum dalam
[`docs/STATUS.md`](docs/STATUS.md), yang dibuat oleh `scripts/status.sh` dari
ledger/jurnal agen, Issue GitHub terbuka, serta laporan oracle dan ekspor
katalog yang tersedia.

Pada `main` yang menjadi dasar audit ini:

- Proyek Gradle Android dan modul `engine-api` beserta tes kontraknya tersedia.
- `rust-core/`, `android-app/engine-bridge/`, dan `qa/oracle-harness/` belum
  tersedia di `main`. Karena itu, mesin statistik Rust, integrasi native, dan
  verifikasi numerik oracle belum dibuktikan sebagai produk.
- Build Android `debug` pernah lulus melalui GitHub Actions pada commit
  `4266394069bf9bcc0abb270b61b34314f5349184` (run
  [50437335393](https://github.com/akunaiku2-ux/FIXStatistik3-SikikAAAA/actions/runs/50437335393)).
  Itu adalah bukti untuk ref tersebut, bukan klaim bahwa setiap commit terbaru
  telah dibangun atau bahwa engine nyata tersedia.
- Tidak ada metode yang dihitung sebagai `implemented` atau `planned` bila
  ekspor katalog kanonik tidak tersedia. Fixture parser milik tes Android
  bukan katalog produk.

Tidak ada pernyataan di README ini bahwa Release Readiness Gate telah lulus.
Periksa `docs/STATUS.md` dan tautan Actions sebelum mengandalkan hasil tertentu.

## Cara membangun

Build produk Android memakai JDK 17, Android SDK yang cocok dengan konfigurasi
Gradle, dan wrapper yang disediakan di `android-app/`. Dari root repository:

```sh
cd android-app
./gradlew :app:testDebugUnitTest
./gradlew :app:assembleDebug
```

Untuk menjalankan tes dan build pada runner GitHub Actions, gunakan workflow
yang sama dengan bukti CI:

```sh
gh workflow run dev-android.yml --ref main \
  -f workspace=product -f variant=debug
```

Lihat [panduan workflow developer](docs/ci/developer-workflows.md) untuk
memeriksa hasil run dan batas workflow. Jalur `workspace=smoke` hanya menguji
proyek QA terpisah; itu bukan build StatForge.

## Membaca dan memperbarui status

Baca [`docs/STATUS.md`](docs/STATUS.md) untuk ringkasan tugas CORE, APP, dan
PLATFORM, Issue terbuka per label, hasil oracle terakhir, serta jumlah metode
bila ekspor katalog tersedia. Untuk memperbaruinya, autentikasi `gh` ke
repository lalu jalankan dari root:

```sh
./scripts/status.sh
```

Skrip gagal tanpa menimpa laporan bila data Issue GitHub tidak dapat diambil,
atau bila ekspor katalog/laporan yang ditemukan tidak valid. Ekspor katalog
kanonik yang dibaca adalah `qa/oracle-harness/reports/method-catalog.json`
(atau `rust-core/method-catalog.json`); laporan oracle dicari di
`qa/oracle-harness/reports/`. Jika sumber tersebut belum ada, laporan
menyatakan data belum tersedia, bukan mengarang angka nol. File fixture di
`android-app/engine-api/src/test/resources/fixtures/` tidak dipakai sebagai
katalog produk.

## Pembagian kerja dan struktur

- **CORE** — mesin statistik Pure Rust dan katalog metode di `rust-core/`.
- **APP** — aplikasi Android di `android-app/`, kecuali `engine-bridge/`.
- **PLATFORM** — CI/CD, skrip, QA/oracle, kontrak bersama, bridge, dan
  dokumentasi platform.

Agen bekerja pada jalur milik masing-masing dan memakai Charter sebagai
kontrak; perubahan lintas-jalur dilakukan melalui Issue, bukan dengan mengubah
berkas milik agen lain.

- `.github/` — workflow dan kebijakan repository.
- `android-app/` — proyek Android, API mesin, dan modul aplikasi.
- `qa/` — smoke test workflow dan pemeriksa kualitas repository; harness oracle
  penuh belum tersedia.
- `scripts/` — pemeriksaan repository dan generator status.
- `docs/CHARTER.md` — salinan Bagian A dari master prompt bersama.
- `docs/progress/<agen>/` — ledger antrean, jurnal bukti, dan traceability.

## Lisensi

Berkas [`LICENSE`](LICENSE) yang sudah ada memuat GNU General Public License
versi 3. Berkas itu dipertahankan sesuai keputusan
[`PLATFORM-0002`](docs/adr/PLATFORM-0002-existing-license.md); README ini tidak
mengubah atau menafsirkan ulang syarat lisensinya. Lihat juga pemberitahuan
pada komponen individual. Kebijakan lisensi dependensi yang boleh ditautkan
ke APK adalah batas terpisah dalam Charter.

## English summary

StatForge is an Android project for statistical and econometric analysis. The
repository currently contains an Android Gradle skeleton and a tested engine
API, but the Rust engine, native bridge, and numerical oracle harness are not
yet present on `main`. See [`docs/STATUS.md`](docs/STATUS.md) for the
timestamped task snapshot and verification evidence; do not infer release
readiness from the product goal.
