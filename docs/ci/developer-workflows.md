# Workflow developer

Ketiga workflow dapat dipicu melalui GitHub Actions pada ref yang dipilih.
Semua memakai runner Linux, izin `contents: read`, batas waktu, dan
pembatalan run lama pada workflow/ref yang sama. Input diteruskan sebagai
argumen, bukan dievaluasi sebagai shell. Lihat hasil run dan ringkasan job
untuk hasil sebenarnya; run yang gagal bukan bukti build yang sukses.

## Rust

```sh
gh workflow run dev-rust.yml --ref BRANCH -f package=PACKAGE -f test_filter=FILTER -f features=FEATURES
```

`package`, `test_filter`, dan `features` opsional. Tanpa package, Cargo
menguji workspace. Default `workspace=product` memerlukan
`rust-core/Cargo.toml` di ref terpilih. `workspace=smoke` menguji proyek
QA terpisah dan tidak menguji mesin statistik.

## Android

```sh
gh workflow run dev-android.yml --ref BRANCH -f variant=debug -f test_filter=TEST_CLASS
gh workflow run dev-android.yml --ref BRANCH -f workspace=product -f variant=debug -f rust_core=absent
```

`variant` adalah `debug` atau `release`; `test_filter` opsional. Default
`workspace=product` memerlukan `android-app/gradlew` di ref terpilih. Input
`rust_core` bernilai `present` (default) atau `absent`; pilihan kedua
memindahkan `rust-core/` keluar dari checkout sementara agar konfigurasi/build
APP dengan bridge kondisional dapat diuji tanpa toolchain Rust. Mode ini tidak
menguji adapter/native bridge. Di product mode, filter `id.statforge.bridge.*`
dijalankan hanya pada `:engine-bridge`, bukan pada modul Android lain. `workspace=smoke`
membangun aplikasi QA kecil,
memeriksa hasil test dan APK smoke, tetapi bukan build StatForge. Setiap build
`workspace=product` memindai seluruh APK/AAB keluaran Gradle dan setiap `.so`
di dalamnya: semua segmen ELF `LOAD` harus ber-alignment minimal `0x4000`.
Mode `rust_core=present` juga gagal jika paket tidak memuat native library;
mode `absent` tetap memeriksa semua library yang ada, tetapi tidak mewajibkan
jumlah minimum. Smoke APK bukan artefak produk dan tidak memakai pemeriksaan ini.
Pada `main` commit
`4266394069bf9bcc0abb270b61b34314f5349184`, build produk `debug` lulus pada
[run Actions 50437335393](https://github.com/akunaiku2-ux/FIXStatistik3-SikikAAAA/actions/runs/50437335393).
Run tersebut membuktikan `testDebugUnitTest` dan `assembleDebug` pada ref itu,
bukan integrasi `engine-bridge` atau build rilis.

## Oracle

```sh
gh workflow run dev-oracle.yml --ref BRANCH -f profile=fast -f method_id=METHOD_ID
```

`profile` adalah `fast` atau `full`; `method_id` opsional dan dapat berisi
keluarga metode. Default `workspace=product` memerlukan
`qa/oracle-harness/Cargo.toml`. Kontrak CLI yang direncanakan untuk P-012:
`cargo run -- --profile PROFILE [--method METHOD_ID]`; integrasi ini belum
dibuktikan karena harness belum ada. `workspace=smoke` hanya menguji
penerusan argumen dan **tidak menjalankan oracle atau menghasilkan fixture**.
Jangan menggunakan keberhasilan smoke sebagai bukti ketepatan numerik.
