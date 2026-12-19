# Pemeriksaan kualitas repositori

Pembaca: kontributor yang memperbaiki check `ci-guard` atau temuan kualitas.

## Pemicu dan hak

`ci-guard` berjalan pada pull request menuju `main` dan setiap push ke `main`.
Concurrency membatalkan run lama pada ref yang sama. Workflow memakai izin
`contents: read`; tidak ada secret, cache, atau build produk.

| Job | Pemeriksaan |
| --- | --- |
| `ownership` | Tes penjaga pada head PR dan kepemilikan path/trailer. |
| `trusted-ownership` | Skrip dari base memeriksa path, trailer, subjek commit, dan judul. |
| `pr-title` | Tes dan validasi judul PR serta subjek commit Conventional Commit. |
| `hygiene` | Tes dan scan pola secret terbatas, emoji, TODO/FIXME komentar, file sementara, dan ukuran. |
| `editorconfig` | `editorconfig-checker` hanya pada file yang berubah dari base. |
| `typos` | Scan ejaan dengan kosakata Indonesian/domain yang ditinjau. |
| `markdown` | Parse YAML/JSON; lint Markdown baseline-aware dan jaga append-only JOURNAL. |
| `links-local` | Lychee memeriksa fragment/tautan lokal dan tautan eksternal. |

Workflow `workflow-lint` terpisah menjalankan `actionlint` saat file workflow
berubah. Versi `editorconfig-checker`, `typos`, dan `lychee` diunduh dari
GitHub Releases dengan SHA-256 yang diverifikasi. Markdown linter dan parser
memakai `package-lock.json`; npm lifecycle scripts dinonaktifkan saat instal.

## Interpretasi hasil

Temuan Markdown yang sama pada base dilaporkan sebagai baseline, tidak dihitung
sebagai regresi. Temuan baru, termasuk duplikat tambahan atau temuan pada baris
JOURNAL baru, menggagalkan job. Riwayat JOURNAL harus tetap menjadi prefix;
MASTER_PROMPT verbatim dikecualikan hanya dari style lint.

Scanner secret memakai sejumlah pola yang diketahui dan tidak menggantikan
audit rahasia penuh. Temuan pada file milik agen lain dicatat untuk pemiliknya;
PLATFORM tidak memformat ulang file tersebut. Check hijau tidak membuktikan
proteksi branch server diwajibkan selama izin administrasi tidak tersedia.

## Reproduksi lokal ringan

```sh
python3 -m unittest discover -s qa/ownership -v
python3 -m unittest discover -s qa/repo-hygiene -v
python3 scripts/check_repo_hygiene.py --skip-commit-scan
npm ci --ignore-scripts --no-audit --no-fund --prefix qa/markdown-lint
node --test qa/markdown-lint/*.test.cjs
node qa/markdown-lint/check-structured.cjs
node qa/markdown-lint/check-markdown.cjs
```

Tautan eksternal dapat gagal karena perubahan jaringan pihak ketiga; ulangi
melalui Actions dan periksa URL yang dilaporkan sebelum menyimpulkan regresi.
