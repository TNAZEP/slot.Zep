#!/usr/bin/env bash
set -euo pipefail

# Read git ls-remote --tags --refs output. Japan is UTC+9 year-round.
month=${1:-$(TZ=JST-9 date +%y.%m)}
[[ "$month" =~ ^[0-9]{2}\.(0[1-9]|1[0-2])$ ]] || exit 1
awk -v month="$month" '
  BEGIN { prefix = "refs/tags/v" month }
  index($2, prefix) == 1 {
    suffix = substr($2, length(prefix) + 1)
    if (suffix ~ /^_([0-9][0-9]|[1-9][0-9][0-9]+)$/) {
      n = substr(suffix, 2) + 0
      if (n > max) max = n
    }
  }
  END { printf "%s_%02d\n", month, max + 1 }
'
