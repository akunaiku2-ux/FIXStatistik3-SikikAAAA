#!/usr/bin/env bash
set -Eeuo pipefail

repo_root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)"
verifier="${repo_root}/scripts/verify_elf_alignment.sh"
tmpdir="$(mktemp -d "${TMPDIR:-/tmp}/elf-alignment-test.XXXXXXXX")"
trap 'rm -rf -- "$tmpdir"' EXIT

fail() {
    printf 'FAIL: %s\n' "$1" >&2
    exit 1
}

pass() {
    printf 'PASS: %s\n' "$1"
}

[[ -x "$verifier" ]] || fail "verifier is missing or not executable: ${verifier}"

mkdir -p "$tmpdir/bin" "$tmpdir/fixtures"
cat > "$tmpdir/bin/fake-readelf" <<'READELF'
#!/usr/bin/env bash
set -Eeuo pipefail

[[ "${1:-}" == "-lW" ]] || {
    echo 'fake readelf expected -lW' >&2
    exit 64
}
input="${@: -1}"
case "$(cat -- "$input")" in
    PASS_MULTI)
        cat <<'OUTPUT'
Program Headers:
  Type           Offset   VirtAddr           PhysAddr           FileSiz  MemSiz   Flg Align
  LOAD           0x000000 0x0000000000000000 0x0000000000000000 0x001000 0x001000 R   0x4000
  LOAD           0x001000 0x0000000000004000 0x0000000000004000 0x001000 0x001000 R E 0x10000
OUTPUT
        ;;
    PASS_AT_LIMIT)
        cat <<'OUTPUT'
Program Headers:
  LOAD 0x000000 0x000000 0x000000 0x001000 0x001000 R E 0x4000
OUTPUT
        ;;
    PASS_ABOVE_LIMIT)
        cat <<'OUTPUT'
Program Headers:
  LOAD 0x000000 0x000000 0x000000 0x001000 0x001000 R E 0x10000
OUTPUT
        ;;
    FAIL_LOW)
        cat <<'OUTPUT'
Program Headers:
  LOAD 0x000000 0x000000 0x000000 0x001000 0x001000 R E 0x2000
OUTPUT
        ;;
    FAIL_ONE_LOW)
        cat <<'OUTPUT'
Program Headers:
  LOAD 0x000000 0x000000 0x000000 0x001000 0x001000 R   0x4000
  LOAD 0x001000 0x000040 0x000040 0x001000 0x001000 R E 0x1000
OUTPUT
        ;;
    FAIL_MALFORMED)
        cat <<'OUTPUT'
Program Headers:
  LOAD 0x000000 0x000000 0x000000 0x001000 0x001000 R E bad-align
OUTPUT
        ;;
    FAIL_NO_LOAD)
        cat <<'OUTPUT'
Program Headers:
  DYNAMIC 0x000000 0x000000 0x000000 0x001000 0x001000 RW 0x8
OUTPUT
        ;;
    FAIL_READER)
        echo 'synthetic readelf failure' >&2
        exit 7
        ;;
    *)
        echo "unknown synthetic ELF marker in ${input}" >&2
        exit 65
        ;;
esac
READELF
chmod +x "$tmpdir/bin/fake-readelf"

write_fixture() {
    printf '%s\n' "$2" > "$tmpdir/fixtures/$1"
}

write_fixture 'direct library.so' PASS_MULTI
write_fixture 'at-limit.so' PASS_AT_LIMIT
write_fixture 'above-limit.so' PASS_ABOVE_LIMIT
write_fixture 'below-limit.so' FAIL_LOW
write_fixture 'one-segment-below.so' FAIL_ONE_LOW
write_fixture 'malformed.so' FAIL_MALFORMED
write_fixture 'no-load.so' FAIL_NO_LOAD
write_fixture 'readelf-error.so' FAIL_READER
write_fixture 'direct.txt' not_an_artifact
printf 'this is not a ZIP archive\n' > "$tmpdir/broken.apk"

python3 - "$tmpdir" <<'PYTHON'
from pathlib import Path
import sys
import zipfile

root = Path(sys.argv[1])
archives = {
    "passing.apk": {
        "lib/arm64-v8a/libstatforge.so": "PASS_MULTI",
        "assets/note.txt": "not an ELF",
        "../../escape.so": "PASS_AT_LIMIT",
    },
    "passing.aab": {
        "base/lib/arm64-v8a/libstatforge.so": "PASS_AT_LIMIT",
    },
    "failing.apk": {
        "lib/arm64-v8a/libgood.so": "PASS_MULTI",
        "lib/arm64-v8a/libbad.so": "FAIL_LOW",
    },
    "failing.aab": {
        "base/lib/arm64-v8a/libbad.so": "FAIL_ONE_LOW",
    },
    "malformed.apk": {
        "lib/arm64-v8a/libbad.so": "FAIL_MALFORMED",
    },
    "empty.apk": {
        "assets/note.txt": "no native library",
    },
}
for archive_name, members in archives.items():
    with zipfile.ZipFile(root / archive_name, "w", compression=zipfile.ZIP_DEFLATED) as archive:
        for name, marker in members.items():
            archive.writestr(name, marker)
PYTHON

run_verifier() {
    READELF="$tmpdir/bin/fake-readelf" "$verifier" "$@"
}

assert_success() {
    local name="$1"
    shift
    if ! run_verifier "$@" >"$tmpdir/stdout" 2>"$tmpdir/stderr"; then
        cat "$tmpdir/stdout" "$tmpdir/stderr" >&2
        fail "$name should pass"
    fi
    pass "$name"
}

assert_failure() {
    local name="$1"
    local expected="$2"
    shift 2
    if run_verifier "$@" >"$tmpdir/stdout" 2>"$tmpdir/stderr"; then
        cat "$tmpdir/stdout" >&2
        fail "$name should fail"
    fi
    if ! grep -Fq -- "$expected" "$tmpdir/stdout" "$tmpdir/stderr"; then
        cat "$tmpdir/stdout" "$tmpdir/stderr" >&2
        fail "$name should report '$expected'"
    fi
    pass "$name"
}

assert_success 'all direct ELF LOAD segments meet the boundary' "$tmpdir/fixtures/direct library.so"
assert_success 'exactly 0x4000 is accepted' "$tmpdir/fixtures/at-limit.so"
assert_success 'alignment above 0x4000 is accepted' "$tmpdir/fixtures/above-limit.so"
assert_success 'every shared object in APK is checked safely' "$tmpdir/passing.apk"
assert_success 'AAB inputs are checked' "$tmpdir/passing.aab"
assert_success 'archive with no .so is allowed by default' "$tmpdir/empty.apk"
assert_success 'multiple input artifacts are supported' "$tmpdir/fixtures/at-limit.so" "$tmpdir/passing.apk"

[[ ! -e "$tmpdir/escape.so" ]] || fail 'archive path traversal escaped the private extraction directory'
pass 'archive path traversal remains inside the temporary directory'

assert_failure 'an alignment below 0x4000 is rejected' 'below 0x4000' "$tmpdir/fixtures/below-limit.so"
assert_failure \
    'one undersized segment rejects a multi-segment ELF' 'below 0x4000' \
    "$tmpdir/fixtures/one-segment-below.so"
assert_failure 'APK fails when any packaged library is undersized' 'below 0x4000' "$tmpdir/failing.apk"
assert_failure 'AAB fails when any packaged library is undersized' 'below 0x4000' "$tmpdir/failing.aab"
assert_failure 'malformed LOAD alignment is rejected' 'could not parse' "$tmpdir/fixtures/malformed.so"
assert_failure 'ELF without a LOAD segment is rejected' 'no LOAD segments' "$tmpdir/fixtures/no-load.so"
assert_failure 'readelf failure is reported' 'readelf failed' "$tmpdir/fixtures/readelf-error.so"
assert_failure 'malformed APK is rejected' 'could not safely read APK/AAB archive' "$tmpdir/broken.apk"
if ! command -v readelf >/dev/null 2>&1; then
    fail 'readelf is required to verify rejection of a malformed ELF file'
fi
printf 'not an ELF file\n' > "$tmpdir/fixtures/real-malformed.so"
if READELF="$(command -v readelf)" \
    "$verifier" "$tmpdir/fixtures/real-malformed.so" \
    >"$tmpdir/stdout" 2>"$tmpdir/stderr"; then
    fail 'a malformed ELF file should be rejected by the real readelf tool'
fi
if ! grep -Fq 'readelf failed' "$tmpdir/stdout" "$tmpdir/stderr"; then
    cat "$tmpdir/stdout" "$tmpdir/stderr" >&2
    fail 'malformed ELF rejection should report readelf failure'
fi
pass 'malformed ELF is rejected by the real readelf tool'
assert_failure 'required native libraries cannot be absent' 'no shared objects' --require-libs "$tmpdir/empty.apk"
assert_failure 'unsupported input type is rejected' 'expected .so, .apk, or .aab' "$tmpdir/fixtures/direct.txt"
assert_failure 'unknown options are rejected' 'unknown option' --bad-option "$tmpdir/fixtures/at-limit.so"
if READELF='missing-readelf-binary' "$verifier" \
    "$tmpdir/fixtures/at-limit.so" >"$tmpdir/stdout" 2>"$tmpdir/stderr"; then
    fail 'missing readelf binary should fail'
fi
if ! grep -Fq 'not executable or not found' "$tmpdir/stdout" "$tmpdir/stderr"; then
    cat "$tmpdir/stdout" "$tmpdir/stderr" >&2
    fail 'missing readelf binary should be reported'
fi
pass 'missing readelf binary is reported'

printf '\nAll ELF alignment verifier tests passed.\n'
