#!/bin/bash
#
# Regenerate the golden fixtures in tests/fixtures from the original
# wxtide32.exe, run under Wine in Docker with TZ=UTC.
#
# Usage: tests/golden/generate.sh [case-name]
# WXTIDE32_DIR points to the WXTide32 4.7 distribution (default ../original-project).
#
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
orig=${WXTIDE32_DIR:-$root/../original-project}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/raw"
cp "$orig/wxtide32.exe" "$orig/harmonic.idx" "$orig/harmonics-2004-06-14.tcd" "$orig/harm_msc" "$work/"
docker build -q -t vtides-wine "$here" >/dev/null
docker run --rm -e WINEDLLOVERRIDES="mscoree,mshtml=" \
  -v "$work:/work" -v "$root/tests/fixtures/cases.txt:/cases.txt:ro" -v "$here/run_cases.sh:/run_cases.sh:ro" \
  vtides-wine bash /run_cases.sh /cases.txt /work/raw "${1:-}"
python3 -I "$here/merge.py" "$work/raw" "$root/tests/fixtures"
