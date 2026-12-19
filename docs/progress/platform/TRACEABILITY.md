# TRACEABILITY PLATFORM — Persyaratan → Bukti

Diperbarui di setiap batas tugas. Setiap baris: persyaratan prompt → file/modul → tes/bukti.

| Persyaratan | File / modul | Tes / bukti | Status |
|---|---|---|---|
| A.0 simpan prompt utuh | `docs/agents/platform/MASTER_PROMPT.md` | `cmp` identik dengan lampiran; [PR #3](https://github.com/akunaiku2-ux/FIXStatistik3-SikikAAAA/pull/3) merged | DONE |
| A.0 LEDGER/JOURNAL/TRACEABILITY | `docs/progress/platform/` | [PR #3](https://github.com/akunaiku2-ux/FIXStatistik3-SikikAAAA/pull/3) merged | DONE |
| P-001 audit + ADR 0001 | `docs/adr/PLATFORM-0001-repository-audit.md` | [PR #4](https://github.com/akunaiku2-ux/FIXStatistik3-SikikAAAA/pull/4), [run PR](https://github.com/akunaiku2-ux/FIXStatistik3-SikikAAAA/actions/runs/50293731728), [run main](https://github.com/akunaiku2-ux/FIXStatistik3-SikikAAAA/actions/runs/50293795910) | DONE |
| P-002 optimasi CI/CD (B.3) | `.github/workflows/` | [PR #12](https://github.com/akunaiku2-ux/FIXStatistik3-SikikAAAA/pull/12), [run PR](https://github.com/akunaiku2-ux/FIXStatistik3-SikikAAAA/actions/runs/50293967425), [run main](https://github.com/akunaiku2-ux/FIXStatistik3-SikikAAAA/actions/runs/50294051872) | DONE |
| P-003 label/templat/berkas akar | `.github/`, `LICENSE`, `.editorconfig`, `.gitignore`, `CONTRIBUTING.md`, `SECURITY.md`, `docs/blockers/platform.md` | Re-audit lima pendekatan: [PR #58](https://github.com/akunaiku2-ux/FIXStatistik3-SikikAAAA/pull/58), PR checks [50439501601](https://github.com/akunaiku2-ux/FIXStatistik3-SikikAAAA/actions/runs/50439501601)/[50439501615](https://github.com/akunaiku2-ux/FIXStatistik3-SikikAAAA/actions/runs/50439501615), main audit [50439554055](https://github.com/akunaiku2-ux/FIXStatistik3-SikikAAAA/actions/runs/50439554055) lulus; Issue #49 ditutup; settings blocker tetap tercatat di `docs/blockers/platform.md` | BLOCKED_EXTERNAL |
| P-004 penjaga kepemilikan (B.5) | `.github/ownership.yml`, `ci-guard.yml` | [PR #17](https://github.com/akunaiku2-ux/FIXStatistik3-SikikAAAA/pull/17); [uji simulasi #18](https://github.com/akunaiku2-ux/FIXStatistik3-SikikAAAA/pull/18) ditutup tanpa merge | DONE |
| P-005 `dev-*` (B.4) | `.github/workflows/dev-*.yml`, `docs/ci/developer-workflows.md` | PR #19/#21/#22/#23/#55/#56 merged; PR checks [ownership](https://github.com/akunaiku2-ux/FIXStatistik3-SikikAAAA/actions/runs/50438154033) and [audit](https://github.com/akunaiku2-ux/FIXStatistik3-SikikAAAA/actions/runs/50438154032), main audit [50438285803](https://github.com/akunaiku2-ux/FIXStatistik3-SikikAAAA/actions/runs/50438285803) and status update [50438514441](https://github.com/akunaiku2-ux/FIXStatistik3-SikikAAAA/actions/runs/50438514441); smoke dispatch tests; product Android debug [50437335393](https://github.com/akunaiku2-ux/FIXStatistik3-SikikAAAA/actions/runs/50437335393); Rust/oracle product guards [50437594932](https://github.com/akunaiku2-ux/FIXStatistik3-SikikAAAA/actions/runs/50437594932) and [50437669430](https://github.com/akunaiku2-ux/FIXStatistik3-SikikAAAA/actions/runs/50437669430) | DONE |
| P-006 CI kualitas repo (B.9) | `.github/workflows/ci-guard.yml`, `scripts/`, `qa/`, `docs/ci/` | Merged by PR #59 as `f246ae1`; PR checks 50443767870/50443767884/50443767868 and main push checks 50444780201/50444780171/50444780206 passed. Local: Python 31, Node 10, 18 YAML/JSON parsed, zero new Markdown/file-hygiene findings. Issue #48 remains open for malicious-rule-change target-event evidence | DONE |
| P-007 CHARTER/README/STATUS (B.9) | `docs/CHARTER.md`, `README.md`, `scripts/status.sh`, `scripts/status.py`, `docs/STATUS.md`, `qa/repo-hygiene/test_charter.py`, `qa/repo-hygiene/test_status.py` | Charter exact-copy test; factual README/build/status guidance; snapshot covers three agents, oracle/catalog as unavailable rather than zero, and open Issues by label. Local: repo-hygiene 36, ownership 9, Markdown Node 11, setup 5, 18 YAML/JSON parsed; `scripts/status.sh --check` passes. PR #62 merged as `d84e2dccf5f3f24340509f0c3d0ac0cfeffdd05c`; PR CI [50449443783](https://github.com/akunaiku2-ux/FIXStatistik3-SikikAAAA/actions/runs/50449443783), audit [50449342578](https://github.com/akunaiku2-ux/FIXStatistik3-SikikAAAA/actions/runs/50449342578), main CI [50449575740](https://github.com/akunaiku2-ux/FIXStatistik3-SikikAAAA/actions/runs/50449575740), and main audit [50449575722](https://github.com/akunaiku2-ux/FIXStatistik3-SikikAAAA/actions/runs/50449575722) pass. Target run [50449443878](https://github.com/akunaiku2-ux/FIXStatistik3-SikikAAAA/actions/runs/50449443878) failed at startup with no checks; not enforcement evidence. | DONE |
| P-008 skema kontrak (A.7.3–A.7.6) | `contracts/v1/*.schema.json`, `qa/contract-tests/`, `.github/workflows/ci-guard.yml` (`contract-schemas`) | DONE: PR #64 merged; seluruh CI pada head final lulus (run `50451775038`), 8 subtes AJV lulus. Validasi engine nyata menunggu CORE output/P-013. | DONE |
| P-009 engine-bridge (B.7) | `android-app/engine-bridge/` | build hijau dengan/tanpa `rust-core/` | TODO |
| P-010 verifikasi 16 KB (B.4) | `scripts/verify_elf_alignment.sh` | skrip gagal bila alignment < 0x4000 | TODO |
| P-011 oracle R infra (B.8) | `tools/oracle_r/` | fixture schema, NIST fetcher | TODO |
| P-012 harness (B.8) | `qa/oracle-harness/` | `ReplayEngine` hijau | TODO |
| P-013 tes kontrak (B.8) | `qa/contract-tests/` | invarian A.7 hijau | TODO |
| P-014 audit lisensi (A.9) | `deny.toml`, `THIRD_PARTY_LICENSES` | `cargo deny check` bersih | TODO |
| P-015 s.d. P-020 fixture oracle | `tools/oracle_r/fixtures/` | laporan per metode | TODO |
| P-021 ci-oracle penuh | `ci-oracle.yml` | subset PR vs penuh main | TODO |
| P-022 E2E emulator | `ci-e2e.yml`, `qa/e2e/` | run hijau di main | TODO |
| P-023 performa | `ci-perf.yml`, `qa/perf/` | benchmark 100k×30, bootstrap 5000× | TODO |
| P-024 release.yml + RRG (B.10) | `release.yml`, `scripts/release_readiness.sh`, `docs/release/READINESS.md` | `dry_run` hijau | TODO |
| P-025 fixture P2 | `tools/oracle_r/fixtures/` | sub-tugas P-025.x | TODO |
| P-026 tangkapan layar | `README.md` | gambar dari emulator CI | TODO |
| P-027 pemantauan berkelanjutan | LEDGER + Issue | CORE/APP FINAL_REPORT atau BLOCKED_EXTERNAL | TODO |
| P-028 evaluasi RRG (A.13) | `docs/release/READINESS.md` | tabel ya/tidak + bukti | TODO |
| P-029 rilis stabil (A.13) | tag `vX.Y.Z`, GitHub Release | APK arm64, SHA256SUMS, SBOM | TODO |
| P-030/P-031 audit 2 putaran (A.3.5) | JOURNAL + tugas baru | dua putaran penuh | TODO |
| P-032 FINAL_REPORT (A.3.5) | `docs/progress/platform/FINAL_REPORT.md` | tabel DoD → bukti | TODO |
