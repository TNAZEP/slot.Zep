#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"

check() {
  local month=$1 expected=$2
  shift 2
  local actual
  actual=$(printf 'sha refs/tags/%s\n' "$@" | bash next-version.sh "$month")
  [[ "$actual" == "$expected" ]] || { echo "Expected $expected, got $actual" >&2; exit 1; }
}

check 26.12 26.12_01 v1.17.0.2 v26.11_12
check 26.12 26.12_02 v26.12_01 v26.12_02-rc
check 26.12 26.12_10 v26.12_09 v26.12_02
check 26.12 26.12_100 v26.12_99
check 27.01 27.01_01 v26.12_99 v26.01_04
