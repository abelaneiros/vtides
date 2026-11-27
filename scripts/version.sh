#!/usr/bin/env bash
#
# Change the vtides version.
#
# Usage: scripts/version.sh [X.Y.Z]
#
# The new version defaults to the current git branch name (one branch per
# version, e.g. branch 1.1.0). Cargo.toml and Cargo.lock are updated and the
# change is committed.
#
set -o errexit
set -o nounset
set -o pipefail

fail() { printf '\033[1;31m!!! %s\033[0m\n' "$*" >&2; exit 1; }
ok()   { printf '\033[1;32m    OK: %s\033[0m\n' "$*"; }

cd "$(dirname "${BASH_SOURCE[0]}")/.."

command -v git   >/dev/null 2>&1 || fail "'git' is not installed or not on the PATH."
command -v cargo >/dev/null 2>&1 || fail "'cargo' is not installed or not on the PATH."

BRANCH="$(git symbolic-ref --quiet --short HEAD)" || fail "HEAD is detached: check out a branch first."
OLD_VERSION="$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)"
NEW_VERSION="${1:-${BRANCH}}"

[[ -z "$(git status --porcelain)" ]] || fail "There are uncommitted changes. Commit or stash them first."
[[ "${NEW_VERSION}" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || fail "Invalid version: '${NEW_VERSION}' (expected X.Y.Z)."
[[ "${NEW_VERSION}" != "${OLD_VERSION}" ]] || fail "The version is already ${NEW_VERSION}."
[[ ! -e "releases/vtides-${NEW_VERSION}-windows-x64.zip" ]] || fail "Already released: releases/vtides-${NEW_VERSION}-windows-x64.zip"

sed -i "0,/^version = \".*\"$/s//version = \"${NEW_VERSION}\"/" Cargo.toml
grep -q "^version = \"${NEW_VERSION}\"$" Cargo.toml || fail "Version not updated in Cargo.toml"
cargo update --quiet --offline --package vtides 2>/dev/null || cargo update --quiet --package vtides
grep -A1 '^name = "vtides"$' Cargo.lock | grep -q "^version = \"${NEW_VERSION}\"$" || fail "Version not updated in Cargo.lock"
ok "Files updated: ${OLD_VERSION} -> ${NEW_VERSION}"

git add Cargo.toml Cargo.lock
git commit --quiet -m "${NEW_VERSION}"
ok "Committed: $(git rev-parse --short HEAD) ${NEW_VERSION}"

# Enable once the remote repository exists:
# git push --quiet -u origin "${BRANCH}"
# ok "Pushed to origin/${BRANCH}"
