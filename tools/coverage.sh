#!/usr/bin/env bash
# The tests under coverage, the Hegel properties' own coverage, and the JavaScript's tests under
# coverage, each failing under its thresholds. CI's coverage check. Hegel runs derandomized, so it
# draws the same cases every run and the coverage numbers don't move.
set -euo pipefail
cd "$(dirname "$0")/.."

export HEGEL_DERANDOMIZE=true

# cargo coverage, whose table lists any uncovered lines. With LCOV_DIR set (CI sets it, for the job
# summary and the coverage artifact), the same run is also written to $LCOV_DIR/$1.lcov, under the
# thresholds too, so the summary shows where it fell short, and its totals to $LCOV_DIR/$1.json.
coverage() {
  local name=$1 status=0
  shift
  cargo coverage "$@" || status=$?
  if [[ -n "${LCOV_DIR:-}" ]]; then
    mkdir -p "$LCOV_DIR"
    cargo llvm-cov report --lcov --output-path "$LCOV_DIR/$name.lcov"
    cargo llvm-cov report --json --summary-only --output-path "$LCOV_DIR/$name.json"
  fi
  return "$status"
}
coverage suite
coverage props --test props
# The launcher and the release scripts, and tests/tsdoc-oracle.test.mjs, which checks the tsdoc-*
# checks' findings against @microsoft/tsdoc (`npm ci` installs it). No branch threshold: the launcher's one branch V8 counts is
# the Windows `.exe` name, and each OS only takes one side of it.
include=(--test-coverage-include='npm/docov/**')
# Windows leaves the release scripts out. Their end-to-end test skips there, since its stand-in gh
# is found by its shebang, and release.yml only runs them on Linux. Their tests still run.
[[ $OSTYPE == msys || $OSTYPE == cygwin ]] || include+=(--test-coverage-include='tools/*.mjs')
node --test --experimental-test-coverage "${include[@]}" --test-coverage-exclude='**/*.test.mjs' \
  --test-coverage-lines=100 --test-coverage-functions=100 \
  npm/launcher.test.mjs tools/release-pr-changelog.test.mjs tests/tsdoc-oracle.test.mjs
