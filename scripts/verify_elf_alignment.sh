#!/usr/bin/env bash
set -Eeuo pipefail

minimum_alignment=0x4000
require_shared_object=false
readelf_bin=''
shared_objects_found=0
shared_objects_verified=0
work_dir="$(mktemp -d "${TMPDIR:-/tmp}/verify-elf-alignment.XXXXXXXX")"
trap 'rm -rf -- "$work_dir"' EXIT

usage() {
    cat <<'USAGE'
Usage: verify_elf_alignment.sh [--require-libs] <file.so|file.apk|file.aab> [...]

Verify that every ELF LOAD segment in each direct .so or packaged .so has
p_align >= 0x4000 (16 KiB). APK and AAB files are read as ZIP archives. By
default an archive with no native libraries is allowed; --require-libs requires
at least one .so across all inputs.

READELF may name a readelf-compatible executable. Otherwise the script tries
Android NDK llvm-readelf, llvm-readelf, and readelf from PATH.
USAGE
}

error() {
    printf 'ERROR: %s\n' "$*" >&2
}

fail() {
    error "$*"
    exit 1
}

resolve_readelf() {
    local candidate
    local -a candidates=()

    if [[ -n "${READELF:-}" ]]; then
        candidates+=("$READELF")
    else
        if [[ -n "${ANDROID_NDK_HOME:-}" ]]; then
            candidates+=("${ANDROID_NDK_HOME}/toolchains/llvm/prebuilt/linux-x86_64/bin/llvm-readelf")
        fi
        if [[ -n "${ANDROID_NDK_ROOT:-}" ]]; then
            candidates+=("${ANDROID_NDK_ROOT}/toolchains/llvm/prebuilt/linux-x86_64/bin/llvm-readelf")
        fi
        if [[ -n "${ANDROID_HOME:-}" ]]; then
            for candidate in "${ANDROID_HOME}"/ndk/*/toolchains/llvm/prebuilt/linux-x86_64/bin/llvm-readelf; do
                [[ -x "$candidate" ]] && candidates+=("$candidate")
            done
        fi
        if [[ -n "${ANDROID_SDK_ROOT:-}" && "${ANDROID_SDK_ROOT}" != "${ANDROID_HOME:-}" ]]; then
            for candidate in "${ANDROID_SDK_ROOT}"/ndk/*/toolchains/llvm/prebuilt/linux-x86_64/bin/llvm-readelf; do
                [[ -x "$candidate" ]] && candidates+=("$candidate")
            done
        fi
        candidates+=(llvm-readelf readelf)
    fi

    for candidate in "${candidates[@]}"; do
        if [[ "$candidate" == */* ]]; then
            if [[ -x "$candidate" && ! -d "$candidate" ]]; then
                readelf_bin="$candidate"
                return 0
            fi
        elif command -v "$candidate" >/dev/null 2>&1; then
            readelf_bin="$(command -v "$candidate")"
            return 0
        fi
    done

    fail "readelf-compatible tool is not executable or not found; set READELF or install readelf/llvm-readelf"
}

verify_elf() {
    local elf_path="$1"
    local label="$2"
    local output
    local alignment
    local hex_digits
    local normalized_hex
    local numeric_alignment
    local load_count=0
    local -a alignments=()

    if [[ -z "$readelf_bin" ]]; then
        resolve_readelf
    fi

    if ! output="$("$readelf_bin" -lW "$elf_path" 2>&1)"; then
        error "readelf failed for ${label}: ${output}"
        return 1
    fi

    mapfile -t alignments < <(awk '$1 == "LOAD" { print $NF }' <<< "$output")
    load_count="${#alignments[@]}"
    if (( load_count == 0 )); then
        error "${label} has no LOAD segments; cannot verify 16 KiB alignment"
        return 1
    fi

    for alignment in "${alignments[@]}"; do
        if [[ ! "$alignment" =~ ^0[xX]([[:xdigit:]]+)$ ]]; then
            error "could not parse LOAD alignment '${alignment}' for ${label}"
            return 1
        fi

        hex_digits="${BASH_REMATCH[1]}"
        normalized_hex="$hex_digits"
        while ((${#normalized_hex} > 1)) && [[ "$normalized_hex" == 0* ]]; do
            normalized_hex="${normalized_hex#0}"
        done

        if ((${#normalized_hex} <= 4)); then
            numeric_alignment=$((16#${normalized_hex}))
            if (( numeric_alignment < minimum_alignment )); then
                error "${label} has LOAD alignment ${alignment}, below 0x4000"
                return 1
            fi
        fi
    done

    shared_objects_verified=$((shared_objects_verified + 1))
    printf 'Verified %s: %d LOAD segments, each aligned to at least 0x4000\n' "$label" "$load_count"
}

extract_archive_shared_objects() {
    local archive_path="$1"
    local destination="$2"

    mkdir -p -- "$destination"
    if ! python3 - "$archive_path" "$destination" <<'PYTHON'
from pathlib import Path
import shutil
import sys
import zipfile

archive_path = Path(sys.argv[1])
destination = Path(sys.argv[2])
try:
    with zipfile.ZipFile(archive_path) as archive:
        index = 0
        for member in archive.infolist():
            if member.is_dir() or not member.filename.lower().endswith(".so"):
                continue
            # Never extract using a path supplied by the archive. A counter-based
            # destination keeps traversal names and duplicate member names harmless.
            target = destination / f"shared-{index:06d}.so"
            try:
                with archive.open(member) as source, target.open("wb") as output:
                    shutil.copyfileobj(source, output)
                (destination / f"shared-{index:06d}.entry").write_text(
                    member.filename, encoding="utf-8", errors="replace"
                )
            except Exception as exc:
                target.unlink(missing_ok=True)
                print(f"cannot extract native library entry {index}: {exc}", file=sys.stderr)
                sys.exit(1)
            index += 1
except (OSError, zipfile.BadZipFile, RuntimeError, ValueError) as exc:
    print(f"invalid APK/AAB ZIP archive: {exc}", file=sys.stderr)
    sys.exit(1)
PYTHON
    then
        fail "could not safely read APK/AAB archive: ${archive_path}"
    fi
}

verify_archive() {
    local archive_path="$1"
    local destination="$2"
    local elf_path
    local entry_file
    local entry_name
    local safe_entry
    local index=0
    local -a extracted=()

    extract_archive_shared_objects "$archive_path" "$destination"
    mapfile -d '' -t extracted < <(find "$destination" -type f -name '*.so' -print0)
    for elf_path in "${extracted[@]}"; do
        entry_file="${elf_path%.so}.entry"
        entry_name="$(<"$entry_file")"
        printf -v safe_entry '%q' "$entry_name"
        if ! verify_elf "$elf_path" "${archive_path}!${safe_entry}"; then
            return 1
        fi
        index=$((index + 1))
    done

    shared_objects_found=$((shared_objects_found + index))
}

inputs=()
while (($#)); do
    case "$1" in
        --require-libs)
            require_shared_object=true
            shift
            ;;
        --help|-h)
            usage
            exit 0
            ;;
        --)
            shift
            inputs+=("$@")
            break
            ;;
        --*)
            error "unknown option: $1"
            usage >&2
            exit 2
            ;;
        *)
            inputs+=("$1")
            shift
            ;;
    esac
done

if ((${#inputs[@]} == 0)); then
    error 'at least one .so, .apk, or .aab input is required'
    usage >&2
    exit 2
fi

for index in "${!inputs[@]}"; do
    artifact="${inputs[$index]}"
    if [[ ! -f "$artifact" ]]; then
        fail "input does not exist or is not a regular file: ${artifact}"
    fi

    lowercase_artifact="${artifact,,}"
    case "$lowercase_artifact" in
        *.so)
            shared_objects_found=$((shared_objects_found + 1))
            if ! verify_elf "$artifact" "$artifact"; then
                exit 1
            fi
            ;;
        *.apk|*.aab)
            if ! verify_archive "$artifact" "${work_dir}/archive-${index}"; then
                exit 1
            fi
            ;;
        *)
            fail "unsupported input '${artifact}'; expected .so, .apk, or .aab"
            ;;
    esac
done

if [[ "$require_shared_object" == true && "$shared_objects_found" == 0 ]]; then
    fail 'no shared objects were found but --require-libs was requested'
fi

if (( shared_objects_found == 0 )); then
    printf 'No shared objects found; no ELF alignment checks were needed.\n'
else
    printf 'Verified %d shared object(s) across all input artifact(s).\n' "$shared_objects_verified"
fi
