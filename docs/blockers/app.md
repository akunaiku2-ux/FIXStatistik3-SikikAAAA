# BLOCKERS AGEN APP

## B-APP-001 — Toolchain/device lokal dan administrasi Actions masih terbatas

- Status: `BLOCKED_EXTERNAL` untuk validasi lokal/device dan administrasi
  Actions; workflow CI host GitHub tersedia dan telah lulus pada checkpoint
  yang dicatat.
- Issue lintas-agen: [Issue #5][i5] (OPEN pada pemeriksaan 2026-12-19).
- Terdeteksi: 2026-12-18 pada A-001; diperbarui pada A-011, 2026-12-19.

### Bukti

1. Pemeriksaan 2026-12-19 kembali menemukan `java`, `javac`, `gradle`,
    `sdkmanager`, `adb`, dan `emulator` tidak tersedia di sandbox APP;
    `JAVA_HOME`, `ANDROID_HOME`, dan `ANDROID_SDK_ROOT` kosong. Karena itu
    tidak ada klaim build lokal, emulator, atau device dari sandbox.
2. `.github/workflows/dev-android.yml` dan `ci-guard.yml` sekarang tersedia.
    Full unfiltered product/debug run `50441152666` (job `155637490273`) sukses
    pada HEAD `a9e13bba70400c1f249abf9c2f2ede192f583ef2`; raw log chunk 4
    membuktikan `:core-designsystem:testDebugUnitTest` dan build tes berhasil,
    sedangkan chunk 6 membuktikan `:app:assembleDebug` dan
    `BUILD SUCCESSFUL in 21s`. Guard `50439945197` (job `155633538947`) juga
    sukses pada SHA yang sama. Ini menggantikan bukti lama yang menyatakan
    workflow belum ada, tetapi bukan bukti runtime perangkat, jumlah XML
    per-case, atau warning-free seluruh log.
3. `gh api repos/akunaiku2-ux/FIXStatistik3-SikikAAAA/actions/permissions`
    pada 2026-12-19 masih menghasilkan HTTP 403 `Resource not accessible by
    integration`. Issue #5 dan Issue #8 tetap OPEN.
4. Autentikasi `gh`, HTTPS push, PR, dan pembacaan run tetap berfungsi.
    Hambatan yang tersisa adalah toolchain/device lokal serta izin endpoint
    administrasi Actions, bukan seluruh akses GitHub atau keberadaan workflow.
5. Checkpoint audit berikutnya memverifikasi assertion font host, KDoc,
    dan status warna terlokalisasi. Commit
    `3408bb586e8fe72d1053951186e0c4757e9eb9a2`
    gagal pada run `50442981570` karena namespace `R` salah; fix
    `e66dd94e939e51f289f954de17b08532171694ef` mengoreksi dua import. Full
    unfiltered product/debug `50443201348` (job `155644123531`) dan guard
    `50443207003` (job `155644138178`) kemudian sukses. Raw log chunk 1
    membuktikan `FILTER:` kosong, chunk 4 test task/build design-system, dan
    chunk 6 assemble app. Ini bukti host, bukan device atau jumlah XML per-case.
6. Checkpoint `da16efa0f8fd1f14d8993fe6fce43381d570cfa1` dan
    `ace82ef3182556307d7bdbd12f35f01f9d0d2b34` mempunyai run/job SUCCESS melalui
    API. Pada run chart `50444170174`, artifact kosong, unduhan raw log EOF, dan
    halaman job truncated/loading. Status API tetap dicatat apa adanya, tetapi
    tidak dinaikkan menjadi bukti raw task, FILTER kosong, atau XML per-case.
7. Run `50444835380` dan `50446623616` berstatus `startup_failure` sebelum job
    karena Actions policy membatasi `pull_request_target` pada public
    repository. Issue #5 comment `7861260870` mencatat annotation dan nol job.
8. Product/debug `50446628691` (job `155655052869`) SUCCESS melalui API pada
    `c7e1b49473b0cf2142868938a156452d2dd11deb`; step selected-tests/assemble
    juga SUCCESS. Artifact kosong dan raw log tidak diklaim telah dibaca.
9. Product/debug `50447240417` (job `155657019526`) dan `50447638766` (job
    `155658283521`) SUCCESS melalui API pada `0620e50` dan `5f1ec9b`.
10. Issue #47: EditorConfig `155658281891` SUCCESS pada guard `50447639561`
    setelah dua path lama masuk diff dan indentasinya diperbaiki pada `5f1ec9b`.
    Comment `7861451480` mencatat bukti; ini bukan EditorConfig seluruh repo.
11. Pembacaan API pada 2026-12-19 mengonfirmasi `50500177497`, `50499733287`,
    dan `50490112631` masing-masing berstatus `startup_failure` dengan
    `total_count=0` job. Ketiganya tidak mempunyai step/log job yang dapat
    diklaim lulus; policy Actions untuk `pull_request_target` tetap terbuka.
12. Product/debug `50500971728` job `155824020189` pada exact HEAD `ca28395`
    SUCCESS dengan raw FILTER kosong, test design-system build 2m 20s, serta
    package/assemble app build 32s. Startup `50500967888` pada SHA yang sama
    tetap `startup_failure` dengan nol job. Hasil host ini tidak menutup
    toolchain/device lokal atau administrasi Actions dan bukan XML per-case.

### Pendekatan yang sudah dicoba

- Menjalankan workflow product/debug tanpa filter root-class dan membaca log
  job untuk memverifikasi task tes serta assemble pada SHA yang sama.
- Setelah REST rate-limit dan EOF pada unduhan langsung, memakai satu dispatch
  terjadwal setelah reset serta signed redirect yang dibaca per chunk melalui
  `fetch_page`; tidak ada dispatch duplikat atau klaim dari exit watcher saja.
- Memakai Robolectric hanya untuk bukti host: callback, semantik, touch
  bounds, font-scale/RTL, resolver warna, observer reduced-motion, dan path
  probe font. Hasil host tidak dinaikkan menjadi sertifikasi rendering, font,
  accessibility, real touch, dynamic-color, atau animator perangkat.
- Memisahkan kegagalan antara dari checkpoint hijau: compile `fda609e`
  diperbaiki oleh `ff2216a`; assertion probe font `0f3f935` yang tidak valid
  pada stub Robolectric diperjelas batasnya oleh `1e87cc6` tanpa mengklaim
  `tnum` lulus.
- Mempertahankan Issue #5 untuk PLATFORM dan tidak memakai kredensial
  alternatif untuk mengelilingi pembatasan administrasi.

### Dampak dan batas

Build, tes host, dan assemble boleh diklaim hanya untuk run/SHA yang secara
eksplisit tercatat. Tidak ada emulator/device UI, rendering atau resolved-font
nyata, TalkBack/accessibility, real-touch, animator-setting perangkat,
dynamic-color runtime, inspeksi APK, lint seluruh repositori, atau closeout
A-011 yang dibuktikan oleh checkpoint ini. Administrasi Actions masih
memerlukan perhatian koneksi/izin GitHub di Arena bila diperlukan.

### Kondisi penyelesaian

PLATFORM menyediakan toolchain Android dan perangkat/emulator yang dapat
diaudit, serta memulihkan akses administrasi Actions yang diperlukan. APP
mengulang pemeriksaan pada SHA hasil perbaikan, menautkan bukti runtime yang
benar-benar tersedia, dan baru dapat mengusulkan penutupan Issue #5 serta
blocker ini setelah kondisi tersebut terpenuhi. Workflow hijau saja tidak
menutup blocker device/runtime.

## B-APP-002 — Transisi Markdown lint dan temuan APP

- Status: `BLOCKED_EXTERNAL` hanya untuk penutupan penuh A-009.1; perbaikan
  jalur APP tetap berjalan serial tanpa menunggu sesuai Issue #35.
- Issue lintas-agen: [Issue #39][i39]; Issue #35 tetap terbuka.
- Terdeteksi: 2026-12-18 pada A-009.1.

### B-APP-002: Bukti

1. Baseline `67a6046` memakai `markdownlint-cli 0.50.1` menghasilkan 2.433
    temuan pada 26 file; 1.586 di antaranya berada pada jalur APP.
2. Kebijakan prompt verbatim, JOURNAL append-only, MD013 prose 80 dengan
    pengecualian tabel/kode, serta MD034/MD060/MD024 kini tersedia pada `main`
    melalui quality gate `f246ae122ed4e0d52e72b6c8640cc49a7e213166`.
    Status lama yang hanya menunjuk PR #28 tidak lagi dipakai sebagai bukti
    terbaru.
3. Empat temuan MD024 pada studi Orion ditangani melalui enam heading unik.
4. Run `50446626776` gagal sebelum lint karena base event `40622d23…` berbeda
    dari parent base merge `cdde7c90…` yaitu `620429e1…`; parent head sesuai
    dengan `c7e1b494…`. Issue #39 mencatat bukti dan permintaan regression test.
5. Diagnostic read-only dengan core policy pada parent aktual menemukan 22
    MD013 pada JOURNAL lama baris 358–389 serta temuan blocker mutable.
    Checkpoint JOURNAL `44d39d1`/`c7e1b49`: 71.283 byte; SHA-256
    `64ec76f5f1c51f3a8d00b7dd3f87af0ddf9e5f4b97d77c3fe2710bb8f165dbb5`.
    Usulan transisi hanya melindungi prefix itu, bukan entri berikutnya.
6. Setelah perbaikan prose, link, dan heading, full lint lokal
    `markdownlint 0.42.2` dengan konfigurasi `main` menemukan nol temuan pada
    `docs/blockers/app.md`. Ini diagnostic lokal, bukan CI Markdown yang masih
    terblokir pada validasi base.
7. Tiga belas continuation APP-0002 dinormalisasi pada `5f1ec9b`; full lint
    lokal ADR dan changed-line delta keduanya nol temuan. Ini tidak menghapus
    22 temuan JOURNAL lama atau memperbaiki validasi base pada Issue #39.
8. Guard `50453532957` pada checkpoint focus `b2599c7` masih gagal sebelum lint
    dengan annotation `checkout merge does not match pull request base and head`
    pada job Markdown `155676884612`. EditorConfig dan job mutable lain SUCCESS;
    hasil ini tidak mengubah bukti base atau 22 temuan JOURNAL lama.
9. Guard `50500179758` pada `06ae2e9` mengulang annotation base/head mismatch
    pada Markdown `155821570643` plus exit code umum. EditorConfig
    `155821570669` dan enam job lain SUCCESS; ini bukan lint penuh hijau
    dan tidak mengubah checkpoint transisi yang masih menunggu PLATFORM.
10. Guard `50500971040` pada `ca28395` mengulang base/head mismatch pada
    Markdown `155824014384`. EditorConfig `155824014419` dan enam job mutable
    lain SUCCESS. Changed-line check lokal tetap diperlukan untuk memisahkan
    temuan baru dari baseline; hasil guard ini bukan lint penuh hijau.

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

Kebijakan sudah tersedia pada `main`, tetapi validasi base PR lama dan
transisi checkpoint APP masih membutuhkan PLATFORM. APP memperbaiki dokumen
mutable miliknya tanpa menunggu, secara serial. Issue #35 secara eksplisit
meminta perbaikan jalur APP dilanjutkan; penanganannya tetap masuk antrean
serial pada batas tugas. Tidak ada reformat massal, perubahan prompt, penulisan
ulang JOURNAL lama, atau klaim lint penuh. A-010 sudah DONE; A-011 sedang
IN_PROGRESS dan A-012 s.d. A-040 TODO.

### B-APP-002: Kondisi penyelesaian

PLATFORM memperbaiki validasi base long-lived PR dan menetapkan checkpoint
transisi APP yang terbukti byte-exact. APP menyelesaikan temuan mutable,
menjaga JOURNAL append-only, mengulang pemeriksaan yang berlaku, dan menautkan
bukti pada Issue #35 serta A-009.1.

## B-APP-003 — Transisi subjek commit pada quality gate

- Status: hambatan eksternal pada closeout PR #46; A-011 tetap IN_PROGRESS.
- Issue lintas-agen: [Issue #50][i50].

### B-APP-003: Bukti

1. Run `50446626776` pada job `pr-title` menolak sepuluh subjek: sembilan dari
    history APP dan checkpoint `44d39d18de280c3aa36a88b42d35df74455787e7`.
    Commit baru `c7e1b49473b0cf2142868938a156452d2dd11deb` memakai subjek
    lowercase dan tidak muncul pada annotation.
2. Issue #50 comment `7861252158` memuat seluruh SHA/subjek. Loader saat ini
    hanya mengizinkan enam pengecualian PLATFORM, sehingga APP tidak dapat
    menambah pengecualian melalui jalur miliknya.
3. Guard `50447220356`, `50447639561`, dan `50453532957` tetap memuat annotation
    sepuluh SHA yang sama. HEAD lowercase `0620e50`, `5f1ec9b`, `c7d77da`,
    `7691d0b`, dan `b2599c7` tidak muncul; ini bukan pembuktian bahwa range
    historis telah memenuhi policy. Job terbaru adalah pr-title `155676884654`.
4. Pr-title `155821570770` pada guard `50500179758` masih menolak sepuluh SHA
    historis yang sama. Subject lowercase `06ae2e9` tidak muncul dalam
    annotation; history tetap tidak di-rewrite dan quality gate belum hijau.
5. Pr-title `155824014161` pada guard `50500971040` masih menolak sepuluh SHA
    historis yang sama pada exact HEAD `ca28395`. Subject lowercase `ca28395`
    tidak muncul dalam annotation; history tetap tidak di-rewrite dan quality
    gate belum hijau.

### B-APP-003: Pendekatan yang sudah dicoba

- Commit baru memakai subjek lowercase dan trailer akhir `Agent: app`.
- Meminta mekanisme transisi yang direview tanpa rewrite/force-push, tanpa
  `--no-verify`, dan tanpa menonaktifkan check.

### B-APP-003: Dampak dan batas

PR #46 belum dapat diklaim memenuhi quality gate atau siap merge. Kegagalan
subjek history dipisahkan dari job hygiene/EditorConfig/ownership yang SUCCESS.
Tidak ada DONE, merge, atau kepatuhan literal history yang diklaim.

### B-APP-003: Kondisi penyelesaian

PLATFORM menetapkan mekanisme transisi untuk range SHA yang telah direview.
APP mengulang guard pada exact HEAD setelah kebijakan tersedia dan tetap
memakai subjek lowercase untuk setiap commit baru.

## B-APP-004 — Verifikasi keyboard popup overflow pada host Robolectric

- Status: RESOLVED_HOST pada exact HEAD `ca28395`; validasi emulator/device,
  keyboard fisik/Switch Access, dan TalkBack tetap terbuka di B-APP-001 serta
  tugas masing-masing. A-011 tetap IN_PROGRESS.
- Terdeteksi: 2026-12-19 pada audit focus/overflow A-011.

### B-APP-004: Bukti

1. `a12352ff3db4cc818c2ede38114487e91deb9492` menambahkan dua probe menu.
    Product/debug `50487852545` (job `155783764325`) menjalankan full
    unfiltered suite dan gagal pada tepat dua dari 85 tes: item
    `destination-menu-output-studio` dan `profile-menu-neutral` tetap
    `Focused=false` setelah `requestFocus()`.
2. `5c5c6752a98f9188408b2c9b7ed9e6d4f5e8b632` menambahkan injeksi Tab melalui
    owner item sebelum request focus. Product/debug `50488318339` (job
    `155785195861`) tetap gagal pada dua tes dan assertion yang sama. Tidak
    ada callback item atau disposal sesudah assertion yang dapat diklaim.
3. Kedua probe ditarik dari suite default dan file test dikembalikan
    byte-exact ke `1b42a95`; tidak ada ignore/disable/filter. SHA, run, dan
    kegagalan tetap tersedia pada pushed history serta JOURNAL. Pada checkpoint
    penarikan inventaris kembali 83 `@Test` sebagai hitungan source, bukan
    hasil eksekusi atau hitungan XML per-case.
4. Attempt pertama `70b5d82` pada job `155786644546` gagal resolusi plugin
    Kotlin sebelum kompilasi. Rerun attempt `155787064623` pada run
    `50488791009` kemudian SUCCESS; raw chunk 0/2/5 membuktikan FILTER kosong,
    test task design-system dengan build 2m 10s, serta assemble app dengan
    build 27s. Guard `50488795420` juga menemukan tiga error indentasi
    ordered-list EditorConfig; continuation telah dinormalisasi menjadi empat
    spasi pada checkpoint dokumentasi berikutnya. Attempt merah tetap tercatat.
5. Guard `50489314943` pada `918385f` membuktikan EditorConfig SUCCESS dengan
    nol annotation; Markdown base-identity dan sepuluh subjek historis tetap
    FAIL. Checkpoint berikutnya menambah empat test non-popup sehingga
    inventaris source menjadi 87 `@Test`/20 file tanpa ignored. Test tersebut
    tidak mengubah `ComponentFocusUiTest.kt`, produksi, atau status blocker ini;
    hasil exact-HEAD mereka belum diklaim pada saat checkpoint dibuat.
6. Product/debug `50489685961` job `155789376226` pada
    `5a99491610617907e3f0606a170f1674a6bf01ba` kemudian SUCCESS. Raw chunk 0/2/5
    membuktikan FILTER kosong, compile/test design-system build 2m 21s, serta
    package/assemble app build 32s; ini bukan hitungan XML per-case. Guard
    `50489685357` membuktikan EditorConfig plus enam job lain SUCCESS, sedangkan
    Markdown base-identity dan sepuluh subjek historis tetap FAIL. Empat test
    non-popup tidak menutup atribusi host/produksi atau keyboard blocker ini.
7. Dokumentasi API resmi membuktikan `requestInputMode` mempunyai return Boolean
    dan dapat gagal, bukan bahwa request selama komposisi pada wrapper lama
    pasti berhasil. Diagnostik `PopupFocusDiagnosticsUiTest` meminta keyboard
    pada `runOnIdle`, memverifikasi mode/return, lalu mengulang vertical overflow
    dengan Enter tanpa Tab. Action/return `RequestFocus` dan `Focused` dimuat
    dalam assertion untuk atribusi raw log. Produksi dan `ComponentFocusUiTest.kt`
    tidak berubah; inventaris sementara 88 `@Test`/21 file dan hasil CI belum
    diklaim pada checkpoint ini.
8. Run `50499734779` job `155820189792` pada `43eefd7` FAIL dengan tepat satu
    dari 88 test. Parent Keyboard sudah diverifikasi dan action `RequestFocus`
    ada/tidak null, tetapi return action false serta `Focused=false`; build FAIL
    dalam 2m 18s dengan FILTER kosong. Callback/disposal tidak tercapai. Ini
    menolak action-absent/parent-Touch sebagai penjelasan tunggal, tetapi belum
    membuktikan owner popup atau defek produksi.
9. Checkpoint berikutnya mengganti diagnostik StatForge sementara dengan dua
    kontrol raw Material3 `DropdownMenu`: parent-only versus popup-local keyboard
    request. Mode parent/popup, identitas view/InputModeManager, return action,
    dan `Focused` direkam dalam assertion. Inventaris sementara 89 `@Test`/21
    file; hasil kontrol belum diklaim dan run merah sebelumnya tetap di history.
10. Product/debug `50500178711` job `155821572022` pada
    `06ae2e9c1998da6e14e773028f23ec6588edd01f` FAIL dengan raw FILTER kosong,
    89 test/tepat satu failure, dan build 1m 52s. Parent-only melaporkan parent
    Keyboard tetapi popup awal/akhir Touch, `popupRequestResult=null`, view dan
    manager berbeda, return RequestFocus false, serta focused=false. Kontrol
    popup-local tidak menjadi failure; ringkasan 89/1 hanya menyebut parent-only
    sehingga focus, Space, callback, dan disposal pada metode tersebut lulus.
    Ini membuktikan owner input pada host Robolectric, bukan defek produksi atau
    perilaku keyboard fisik/device; assemble tidak tercapai.
11. Source resmi Compose UI `1.13.1` pada commit rilis
    `baec1a2224f4776c726619546fdf561d8ea17fa0` membuktikan default
    `ComposeUiTestConfig` adalah Touch dan konfigurasi eksplisit menerapkan mode
    melalui Instrumentation sebelum activity rule dievaluasi. Ini menjadi dasar
    setup berikutnya, bukan alasan mengubah produksi atau menyalakan flag legacy.
12. Checkpoint berikutnya yang belum dieksekusi memakai
    `ComposeUiTestConfig(inputMode = InputMode.Keyboard)` pada focus suite dan
    diagnostik popup, menghapus request manual selama komposisi, serta menguji
    satu raw menu tanpa request manual dan dua overflow StatForge sampai
    aktivasi/disposal. Inventaris source menjadi 90 `@Test`/21 file tanpa
    ignored; produksi/build tidak berubah dan hasil exact-HEAD belum diklaim.
13. Product/debug `50500971728` job `155824020189` pada exact HEAD
    `ca28395842fe3cf112ea34ed12681785b97ac050` SUCCESS. Raw chunk 0/2/5
    membuktikan FILTER kosong, compile/test design-system build 2m 20s, serta
    package/assemble app build 32s. Assertion host pada vertical overflow
    memverifikasi focus overflow/item, Enter untuk membuka, Space untuk
    mengaktifkan `output-studio` tepat satu kali, dan node menu nol setelah
    disposal. Profile overflow memverifikasi Space untuk membuka, Enter untuk
    mengaktifkan `neutral` tepat satu kali, serta disposal. Kontrol raw juga
    memverifikasi popup Keyboard, focus, aktivasi, callback, dan disposal.
    Ini memenuhi kondisi host blocker tanpa production workaround; workflow
    tidak mengekspor XML sehingga inventaris 90 `@Test`/21 file tetap source
    count, bukan klaim `90/90` atau hasil keyboard fisik/device.
14. Guard terbaru `50501690597` pada docs HEAD `fc110a5` mengulang tujuh
    SUCCESS/dua FAIL policy; startup `50501690809` mempunyai nol job. Source
    ter-pin Material3 `1.5.0` commit
    `919e948eaa351c590e7e6fc89d4014fad7a6e78c` dan Compose UI `1.13.1` commit
    `baec1a2224f4776c726619546fdf561d8ea17fa0` memisahkan owner menu dismissal
    dan Popup Back/Escape, tetapi tidak membuktikan focus restoration.
    Checkpoint test-only berikutnya menambah satu kontrol raw Escape dengan
    assertion dismissal/nol callback/node menu nol/focus trigger. Inventaris
    source sementara menjadi 91 `@Test`/21 file tanpa ignored; hasil
    exact-HEAD belum diklaim dan produksi tidak berubah.
15. Exact HEAD `8cd2fe8d519eaa1a87d369f27e1eec6853bb2065` product/debug
    `50502277326` job `155828044987` dengan FILTER kosong gagal tepat satu dari
    91 test pada `rawDropdownMenuEscapeDismissesAndRestoresTriggerFocus`:
    `dismissRequests=0 activations=0 menuNodes=1 triggerFocused=true`.
    Assertion dismissal mengharapkan satu dan menerima nol; compile test Kotlin
    berhasil, build FAIL dalam 1m55s, assemble tidak tercapai. Unduhan log awal
    EOF/nol byte bukan bukti penyebab; raw endpoint resmi per-step akhirnya
    terbaca. Source ter-pin menunjukkan dispatcher memakai
    `semanticsNode.root`, sedangkan handler Escape pada `PopupLayout`; owner
    child/window dan keyDispatcherState Robolectric belum teratribusi. Nilai
    trigger focused saat menu terbuka tidak membuktikan transisi restoration.
    Refinement test-only berikutnya mengirim Escape ke view teratas dan merekam
    hierarki/dispatch/`onFocusChanged`, tanpa perubahan produksi/input-mode
    workaround dan tanpa menghapus hasil merah; hasilnya belum diklaim.
    Guard `50502274974` tujuh SUCCESS/dua FAIL policy; startup `50502271828`
    nol job. Source count tetap 91 `@Test`/21 file tanpa ignored, bukan XML.
16. Exact HEAD `28028be19ffc17183c4b00ee8b0e1268314fedbf` product/debug
    `50503086824` job `155830544557` SUCCESS dengan FILTER kosong. Raw chunk
    0/2/5 membuktikan compile/test design-system build 2m26s serta
    package/assemble app build 33s. Metode raw Escape yang direfinement lulus
    pada host untuk satu dismissal, nol aktivasi, node menu nol, dan final
    trigger focus. Log sukses tidak mengekspor XML atau mencetak diagnostic
    string sehingga tidak ada klaim `91/91`, urutan dispatch/focus restoration,
    atau inspeksi APK. Guard `50503088751` tujuh SUCCESS/dua FAIL policy;
    pr-title tetap sepuluh subjek historis tanpa SHA baru; startup
    `50503085815` nol job. Source count tetap 91 `@Test`/21 file tanpa ignored.
    Kontrol raw ini tidak menggantikan Escape StatForge, Escape topmost
    berlapis, Direction-key grouped-choice, restoration sheet/dialog, atau
    validasi keyboard fisik/Switch Access/device; semuanya tetap terbuka.
17. Increment test-only berikutnya menambah enam diagnostik pending: Escape
    vertical/profile StatForge, owner window untuk dua Popup, dan Direction-key
    interior horizontal/vertical/profile. Escape StatForge menassert nol
    callback/node menu nol/final trigger focus, bukan urutan restoration.
    Topmost mencatat rootId/`hasWindowFocus`/focus/hierarki dan hanya dispatch
    jika tepat satu owner fokus; owner ambigu adalah batas diagnostik host,
    sedangkan direct-to-second bukan bukti LIFO. Arrow tidak mengasumsikan
    wrapping atau selection-on-focus. Source inventory pending menjadi 97
    `@Test`/21 file tanpa ignored, bukan XML; produksi/build tidak berubah dan
    hasil exact-HEAD baru belum diklaim. Green terakhir tetap `28028be`/
    `50503086824`; seluruh acceptance di atas tetap terbuka.

18. Exact HEAD `070724b3b6bb4e2683d69ed0f0c864975a87e656` product/debug
    `50504111186` job `155833687967` dengan FILTER kosong FAIL: raw chunk 2
    mencatat 97 test dan tepat satu failure pada probe dua-popup. Owner aktual
    adalah parent (`focusedOwnerNames=[parent]`, `windowFocus=true`), sedangkan
    first/second `windowFocus=false`; event mengenai parent DecorView dengan
    down/up `false` dan dismissal `0/0`. Ini adalah host limitation untuk
    topmost, bukan bukti Escape-LIFO atau defek produksi. Probe ditarik tanpa
    ignore/filter/perubahan produksi; run merah tetap pada pushed history.
    Lima diagnostik lain tetap dalam source dan inventaris menjadi 96 `@Test`/
    21 file sebagai source count, bukan XML. Run exact-HEAD pengganti belum
    diklaim; green terakhir tetap `28028be`/`50503086824`. Guard `50504114650`
    tujuh SUCCESS/dua FAIL policy dan startup `50504110906` nol job. B-APP-004
    tetap RESOLVED_HOST hanya untuk lingkup `ca28395`; topmost/V-07/device dan
    A-011 tetap terbuka/IN_PROGRESS tanpa merge/DONE.

19. Exact HEAD `45f59796b2bf96c2ca778322695373ed30e62e27` product/debug
    `50505376830` job `155837629205` SUCCESS 2m23s setelah probe topmost
    ditarik. Raw chunk 0/2/5 dari enam membuktikan product/debug/FILTER
    kosong, compile/test Kotlin design-system build 1m50s, lalu package/
    assemble app build 21s. Tidak ada artifact; log sukses tidak mencetak
    XML/per-case atau diagnostic string sehingga tidak ada klaim `96/96`,
    lima diagnostik individually proven, restoration, atau APK inspection.
    Guard `50505373222` tujuh SUCCESS/dua FAIL policy; typos `155837613344`
    dan EditorConfig `155837613459` SUCCESS tanpa annotation. Markdown
    `155837613416` tetap base/head mismatch dan pr-title `155837613449`
    menamai sepuluh SHA historis tanpa `45f5979`; startup `50505368828`
    nol job. Source inventory tetap 96 `@Test`/21 file tanpa ignored.
    Audit produksi menemukan DropdownMenu overflow tetapi tidak menemukan
    sheet/dialog StatForge non-test. Topmost, Direction-key boundary,
    restoration, keyboard fisik/Switch Access, V-07, runtime/device, lint
    repo, full-guard-green, dan A-011 tetap terbuka/IN_PROGRESS tanpa
    merge/DONE; B-APP-004 hanya RESOLVED_HOST untuk lingkup `ca28395`.

20. Commit `f4f5066d8893b3fde524a3cfc22eb5f5bcf27123` memperluas tiga
    diagnostik Direction-key dengan enam pemeriksaan tepi tanpa menambah
    `@Test`: tepat satu dari dua item harus tetap fokus dan callback nol.
    Tidak ada pilihan wrap/stay atau klaim device. Product `50508790474`/job
    `155848196169` FAIL 1m20s karena compile test Kotlin baris 369
    `RETURN_TYPE_MISMATCH` (`Boolean` versus `Boolean?`), build 1m15s;
    assertion boundary belum tereksekusi dan assemble tidak tercapai. Guard
    `50508791692` tujuh SUCCESS/dua FAIL policy; startup `50508789330` nol
    job. Commit `c6833ca` memperbaiki nullability dengan `== true` tanpa
    amend. Product pengganti `50509013434`/job `155848897339` SUCCESS 3m12s;
    raw chunk 0/2/5 dari enam membuktikan FILTER kosong, test build 2m32s,
    dan assemble app build 31s. Tidak ada artifact/XML per-case/actual edge
    destination; bukan klaim wrap/stay atau diagnostik individual. Guard
    `50509015452` tujuh SUCCESS/dua FAIL policy; startup `50509012241` nol
    job. Source inventory tetap 96 `@Test`/21 file tanpa ignored. Topmost,
    actual wrap/stay, restoration, keyboard fisik/Switch Access, V-07,
    runtime/device, lint repo, full-guard-green, dan A-011 tetap
    terbuka/IN_PROGRESS tanpa merge/DONE.

21. Commit `e76636e63cdb1e9aeecb0bb9da5f9beb365f1868` menambahkan event
    passed/standard-stream dan empat print site diagnostik tanpa `@Test` baru
    atau perubahan production source, target popup, filter, dan assertion
    containment.
    Dua Escape StatForge kini mencatat node tag dan focus trigger sebelum
    dispatch. Raw message/hook-copy exact; trailer akhir `Agent: app`. Product
    `50510793546`/job `155854423199` SUCCESS 2m58s. Seluruh delapan raw chunk
    step 5 dibaca: FILTER kosong, enam metode Direction/Escape PASSED dengan
    sembilan diagnostik, test build 2m22s, dan assemble app 30s. Artifact nol;
    bukan XML `96/96` atau inspeksi APK. Warning Java 17 versus SDK 36/37 ada.
    Direction mencatat item awal tetap fokus pada tepi fixture dua item hanya
    sebagai observasi host, bukan kebijakan wrap/stay umum atau device. Escape
    raw/StatForge mencatat PopupLayout dan down/tracking/up true; node tag
    StatForge 2 lalu 0 serta callback kosong bukan jumlah popup/topmost. Semua
    trigger fokus true sebelum dan sesudah sehingga restoration tidak
    dibuktikan.
    Guard `50510784348` enam SUCCESS/tiga FAIL: links-local mempunyai local step
    SUCCESS tetapi external step tiga connection failed pada URL ADR lama;
    Markdown base/head mismatch dan pr-title sepuluh SHA historis tanpa SHA
    baru.
    Tidak ada klaim transient tanpa rerun. Startup `50510781345` nol job. Source
    tetap 96 `@Test`/21 file tanpa ignored. Topmost, restoration, sheet/dialog,
    keyboard fisik/Switch Access, V-07, runtime/device, lint repo,
    full-guard-green, dan A-011 tetap terbuka/IN_PROGRESS tanpa merge/DONE.

22. Evidence post-sync `a9656b2` dilengkapi: guard `50511694705` final
    enam SUCCESS/tiga FAIL pada 2026-12-19T16:41:31Z; links-local mencatat
    916 total/909 OK/tujuh HTTP 429/tiga redirect, Markdown base/head
    mismatch, pr-title sepuluh historis, dan startup `50511694927` nol job.
    PR body 15.159 byte serta Issue comment `7870770699` 1.502 byte/delapan
    komentar sudah exact sebelum append; tidak ada product docs-only.
    Commit `7a03ce7c145df26714a1bda86c1c68018c204f73` menambah tiga test
    RTL tanpa produksi. Product `50514813491`/job `155866833016` SUCCESS
    2m39s; seluruh delapan raw chunk dibaca, FILTER kosong, test 2m7s dan
    assemble 25s. Tab dua langkah serta Direction interior horizontal/
    profile PASSED dengan layoutDirection=Rtl dan bounds aktual. Center X
    Tab 291.0/230.0, profile 296.0/244.0, horizontal 288.5/240.5; final
    Direction first=true/second=false dan callback nol. Tidak ada third-Tab,
    edge wrap/stay, selection-on-focus, keyboard fisik/Switch Access, atau
    device claim. Guard `50514794864` tujuh SUCCESS/dua FAIL; startup
    `50514789974` nol job.
    Commit `fd2c97024ad63eeb9c5931cfe5f813b426ea515f` menambah satu probe
    focus-entry insertion-only tanpa mengubah raw Escape/diagnostik lama.
    Product `50515368743`/job `155868541809` SUCCESS 2m19s; seluruh delapan
    raw chunk dibaca, FILTER kosong, test 1m46s dan assemble 23s. Probe
    PASSED dengan triggerFocusedBeforeOpen=true,
    triggerFocusedAfterOpen=true, itemFocusedAfterOpen=false, menuNodes=2,
    navigations=[]. Item tidak di-requestFocus sebelum sampel;
    focus entry otomatis tidak teramati pada fixture host, sedangkan
    aktivasi lama memakai explicit item focus. Ini bukan generalisasi defek
    produksi/device atau bukti restoration/topmost/LIFO/sheet/dialog. Guard
    `50515374485` tujuh SUCCESS/dua FAIL; startup `50515371747` nol job.
    Artifact kedua product nol dan warning Java 17 versus SDK 36/37 tetap
    ada. Source menjadi 100 `@Test`/21 file tanpa ignored, bukan XML 100/100.
    A-011 IN_PROGRESS, V-07 PENDING_ANDROID, B-APP-004 tetap RESOLVED_HOST
    hanya untuk `ca28395`; seluruh bukti lama/merah append-only tanpa
    merge/DONE.

23. Commit `c4e94d711fe1f7baea4b84513a7b3aa4c297abf5`
    menambah assertion Tab ketiga pada test RTL yang sudah ada, empat baris
    pada satu file test tanpa production source atau `@Test` baru. Raw
    message 642 byte. SHA-256 pesan:
    `3dbcb6b35662fc45ecd616cf947b9a0de008ffa729a7ad9401394ffc24caa02b`.
    Raw/hook-copy exact dan trailer akhir `Agent: app`. Product/debug
    `50521784192`/job `155888558804` SUCCESS dalam 2m13s; seluruh delapan raw
    chunk dibaca dengan FILTER kosong, test build 1m44s, package/assemble app,
    dan assemble 21s. Artifact nol serta warning Java 17 versus SDK 36/37 ada.
    `tabOrderFollowsTaskOrderInRtl PASSED`: Tab ketiga mengembalikan focus ke
    first action, second action tidak focused, dan activation callbacks nol.
    Ini hanya melengkapi siklus Tab pada fixture dua aksi host Robolectric;
    bukan Direction-key edge wrap/stay, selection-on-focus, restoration,
    topmost/LIFO, sheet/dialog, keyboard fisik/Switch Access, device, atau
    absence-of-indicator claim. Diagnostik Direction/Escape/focus-entry lama
    tetap PASSED; raw Escape tetap `dismissRequests=1 activations=0 menuNodes=0`
    dan endpoint trigger focus tidak membuktikan restoration. Guard
    `50521784308` tujuh SUCCESS/dua FAIL (pr-title `155888554750`, Markdown
    `155888554795`); startup `50521780125` nol job. Links-local, typos, dan
    EditorConfig zero annotations; Markdown base/head mismatch dan pr-title
    sepuluh historis tanpa `c4e94d7`. Source tetap 100 `@Test`/21 file tanpa
    ignored, bukan XML `100/100`. A-011 IN_PROGRESS, V-07 PENDING_ANDROID,
    B-APP-004 hanya RESOLVED_HOST untuk `ca28395`; evidence lama/merah
    append-only tanpa merge/DONE.

### B-APP-004: Pendekatan yang sudah dicoba

- Memfokuskan overflow dengan Enter/Space, membuka menu, melakukan
  `performScrollTo()`, lalu meminta focus item dan mengaktifkannya dengan key.
- Mengulang probe dengan Tab melalui node item agar owner popup menerima key
  sebelum `requestFocus()`; hasil assertion tetap `Focused=false`.
- Membaca implementasi Material3 yang mendelegasikan item ke `clickable`.
  Fakta source tersebut tidak cukup untuk menyalahkan produksi atau
  Robolectric, sehingga tidak ada perubahan komponen produksi berdasarkan
  spekulasi.

### B-APP-004: Dampak dan batas

Keyboard focus, activation, callback, dan disposal menu overflow StatForge
terverifikasi pada host Robolectric exact HEAD `ca28395` melalui run
`50500971728`. Hasil ini menggantikan status unverified sebelumnya hanya untuk
lingkup host; kontrol raw tidak dipakai sebagai pengganti komponen StatForge.
Bukti tersebut tidak mencakup Escape, focus restoration, atau arrow-group;
kontrol raw Escape pada checkpoint berikutnya belum dieksekusi dan tidak
mengubah batas ini. Touch callback/disposal dan focus non-popup tetap bukti
terpisah. Penarikan/
penggantian probe bukan penghapusan bukti merah. Tidak ada keyboard fisik/
Switch Access/TalkBack/device, pixel ring, atau A-011 DONE yang diklaim.

Pembaruan 2026-12-19T15:06:52Z: run merah `50502277326` menegaskan kontrol raw
Escape belum lulus; refinement owner injeksi berikutnya belum mempunyai hasil
dan tidak mengubah batas historis di atas. Kontrak V-07 juga menuntut
restoration setelah sheet/dialog, Escape hanya pada topmost transient layer,
dan validasi keyboard fisik/Switch Access. Audit production saat ini menemukan
DropdownMenu tetapi belum komponen sheet/dialog StatForge, sehingga kontrol
menu raw tidak dapat menutup acceptance tersebut.

### B-APP-004: Kondisi penyelesaian

Kondisi host telah terpenuhi dengan konfigurasi owner/input-mode yang valid,
assertion focus/key event pada popup, serta full unfiltered product/debug dan
assemble pada exact HEAD. Jika defek produksi baru terbukti, perbaiki komponen
APP lalu ulang full unfiltered product/debug pada exact HEAD baru. Pertahankan
seluruh run merah. Validasi Android/device yang tersedia tetap dilacak pada
B-APP-001 dan tugas runtime/accessibility, bukan ditutup oleh status host ini.

[i5]: https://github.com/akunaiku2-ux/FIXStatistik3-SikikAAAA/issues/5
[i39]: https://github.com/akunaiku2-ux/FIXStatistik3-SikikAAAA/issues/39
[i50]: https://github.com/akunaiku2-ux/FIXStatistik3-SikikAAAA/issues/50
