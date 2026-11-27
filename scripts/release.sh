#!/usr/bin/env bash
#
# Release build script.
#
# Steps:
#   0. preflight: the version is the git branch name and must match Cargo.toml;
#      releases/vtides-<version>-windows-x64.zip must not exist yet
#   1. cargo test                                   -> all tests must pass
#   2. cross build --target x86_64-pc-windows-gnu --release --target-dir target/cross
#                                                   -> vtides.exe (with Windows version info)
#   3. vtides-<version>-src.zip                     -> source code of this release (GPL)
#   4. vtides-<version>-windows-x64.zip             -> portable Windows package:
#      vtides.exe, data files, vtides.cfg, COPYING, NOTICE, AUTHORS, README.md,
#      docs/help.md and the source zip
#   5. copy the package into ./releases
#
# The script never writes to git. Any failure stops the script and logs the
# offending step.
#
set -o errexit
set -o nounset
set -o pipefail

readonly SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
readonly ROOT_DIR="$(cd "${SCRIPT_DIR}/.." && pwd)"

readonly TARGET_TRIPLE="x86_64-pc-windows-gnu"
readonly CROSS_TARGET_DIR="${ROOT_DIR}/target/cross"
readonly RELEASE_BUILD_DIR="${CROSS_TARGET_DIR}/${TARGET_TRIPLE}/release"
readonly RELEASES_DIR="${ROOT_DIR}/releases"
readonly DATA_FILES=(harmonics-2004-06-14.tcd harmonic.idx harm_msc vtides.cfg)
readonly DOC_FILES=(COPYING NOTICE AUTHORS README.md)

CURRENT_STEP="initialisation"
STAGING_DIR=""

log()  { printf '\n\033[1;34m==> %s\033[0m\n' "$*"; }
ok()   { printf '\033[1;32m    OK: %s\033[0m\n' "$*"; }
fail() {
    printf '\n\033[1;31m!!! ERROR at step: %s\033[0m\n' "${CURRENT_STEP}" >&2
    printf '\033[1;31m!!! %s\033[0m\n\n' "$*" >&2
    exit 1
}
cleanup() { [[ -n "${STAGING_DIR}" && -d "${STAGING_DIR}" ]] && rm -rf "${STAGING_DIR}"; return 0; }

trap 'fail "The command failed (exit code $?). Check the output above."' ERR
trap cleanup EXIT

mtime_of() {
    local file="$1"
    [[ -f "${file}" ]] && stat -c %Y "${file}" || echo 0
}

newest_source_mtime() {
    find "${ROOT_DIR}/src" "${ROOT_DIR}/build.rs" "${ROOT_DIR}/Cargo.toml" "${ROOT_DIR}/Cargo.lock" \
        -type f -printf '%T@\n' 2>/dev/null \
        | cut -d. -f1 \
        | sort -nr \
        | head -1
}

cd "${ROOT_DIR}"

# ---------------------------------------------------------------------------
# Step 0: preflight checks
# ---------------------------------------------------------------------------
CURRENT_STEP="0/5 preflight checks"
log "${CURRENT_STEP}"

for tool in cargo cross git zip; do
    command -v "${tool}" >/dev/null 2>&1 || fail "'${tool}' is not installed or not on the PATH."
done

# 'git rev-parse --abbrev-ref HEAD' is not used: once a tag shares its name
# with the branch it answers 'heads/<name>'.
VERSION="$(git symbolic-ref --quiet HEAD || true)"
VERSION="${VERSION#refs/heads/}"
[[ -n "${VERSION}" ]] \
    || fail "Could not determine the version: HEAD is detached. Check out the release branch."
[[ "${VERSION}" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] \
    || fail "The branch name '${VERSION}' is not a version (X.Y.Z). Check out the release branch."
readonly VERSION
ok "Version detected (git branch): ${VERSION}"

CARGO_VERSION="$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)"
[[ "${CARGO_VERSION}" == "${VERSION}" ]] \
    || fail "Cargo.toml has version ${CARGO_VERSION} but the branch is ${VERSION}. Run scripts/version.sh first."
ok "Cargo.toml version: ${CARGO_VERSION}"

readonly PACKAGE_NAME="vtides-${VERSION}-windows-x64"
readonly PACKAGE_ZIP="${RELEASES_DIR}/${PACKAGE_NAME}.zip"
readonly SOURCE_NAME="vtides-${VERSION}-src"
readonly EXE_FILE="${RELEASE_BUILD_DIR}/vtides.exe"

[[ -d "${RELEASES_DIR}" ]] || fail "The releases directory does not exist: ${RELEASES_DIR}"
[[ ! -e "${PACKAGE_ZIP}" ]] \
    || fail "This version was already released: ${PACKAGE_ZIP#"${ROOT_DIR}/"}
    Change the version (scripts/version.sh) instead of overwriting a release."
for f in "${DATA_FILES[@]}"; do
    [[ -f "assets/${f}" ]] || fail "Missing data file: assets/${f}"
done
for f in "${DOC_FILES[@]}" docs/help.md; do
    [[ -f "${f}" ]] || fail "Missing file: ${f}"
done
ok "Release package: releases/${PACKAGE_NAME}.zip"

# ---------------------------------------------------------------------------
# Step 1: tests
# ---------------------------------------------------------------------------
CURRENT_STEP="1/5 cargo test"
log "${CURRENT_STEP}"
cargo test
ok "All tests passed."

# ---------------------------------------------------------------------------
# Step 2: cross build for Windows
# ---------------------------------------------------------------------------
CURRENT_STEP="2/5 cross build --target ${TARGET_TRIPLE} --release"
log "${CURRENT_STEP}"
cross build --target "${TARGET_TRIPLE}" --release --target-dir "${CROSS_TARGET_DIR}"

[[ -f "${EXE_FILE}" ]] || fail "The executable was not generated: ${EXE_FILE}"
exe_mtime="$(mtime_of "${EXE_FILE}")"
sources_mtime="$(newest_source_mtime)"
[[ "${exe_mtime}" -ge "${sources_mtime}" ]] \
    || fail "The executable is older than the source code: ${EXE_FILE}
    Delete ./${RELEASE_BUILD_DIR#"${ROOT_DIR}/"} and start the release again."
ok "Executable generated: ${EXE_FILE#"${ROOT_DIR}/"}"

STAGING_DIR="$(mktemp -d)"

# ---------------------------------------------------------------------------
# Step 3: source package
# ---------------------------------------------------------------------------
CURRENT_STEP="3/5 source package ${SOURCE_NAME}.zip"
log "${CURRENT_STEP}"
mkdir -p "${STAGING_DIR}/${SOURCE_NAME}"
if git rev-parse --verify --quiet HEAD >/dev/null; then
    git ls-files --cached --others --exclude-standard -z
else
    git ls-files --others --exclude-standard -z
fi \
    | grep -zv -e '^target/' -e '^releases/' \
    | xargs -0 -I{} cp --parents "{}" "${STAGING_DIR}/${SOURCE_NAME}/"
[[ -f "${STAGING_DIR}/${SOURCE_NAME}/Cargo.toml" && -d "${STAGING_DIR}/${SOURCE_NAME}/src" ]] \
    || fail "The source package is incomplete (Cargo.toml or src/ missing)."
(cd "${STAGING_DIR}" && zip -q -r -X "${SOURCE_NAME}.zip" "${SOURCE_NAME}")
ok "Source package: ${SOURCE_NAME}.zip ($(cd "${STAGING_DIR}/${SOURCE_NAME}" && find . -type f | wc -l) files)"

# ---------------------------------------------------------------------------
# Step 4: Windows package
# ---------------------------------------------------------------------------
CURRENT_STEP="4/5 Windows package ${PACKAGE_NAME}.zip"
log "${CURRENT_STEP}"
readonly PKG="${STAGING_DIR}/${PACKAGE_NAME}"
mkdir -p "${PKG}/docs"
cp "${EXE_FILE}" "${PKG}/vtides.exe"
for f in "${DATA_FILES[@]}"; do cp "assets/${f}" "${PKG}/"; done
for f in "${DOC_FILES[@]}"; do cp "${f}" "${PKG}/"; done
cp docs/help.md "${PKG}/docs/help.md"
cp "${STAGING_DIR}/${SOURCE_NAME}.zip" "${PKG}/"
(cd "${STAGING_DIR}" && zip -q -r -X "${PACKAGE_NAME}.zip" "${PACKAGE_NAME}")
ok "Windows package: ${PACKAGE_NAME}.zip"

# ---------------------------------------------------------------------------
# Step 5: copy into ./releases
# ---------------------------------------------------------------------------
CURRENT_STEP="5/5 copy the package into ./releases"
log "${CURRENT_STEP}"
[[ ! -e "${PACKAGE_ZIP}" ]] || fail "The package appeared while building: ${PACKAGE_ZIP}"
cp "${STAGING_DIR}/${PACKAGE_NAME}.zip" "${PACKAGE_ZIP}"
[[ -f "${PACKAGE_ZIP}" ]] || fail "Could not copy the package into ${RELEASES_DIR}"
ok "Copied: releases/${PACKAGE_NAME}.zip"

log "Release ${VERSION} ready"
unzip -l "${PACKAGE_ZIP}"
