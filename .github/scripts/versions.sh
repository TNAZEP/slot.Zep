#!/usr/bin/env bash
set -euo pipefail

BASEOS_REPO="${BASEOS_REPO:-pvaibhav/BaseOS}"
if [ -n "${ZIP:-}" ]; then
  # The new release does not exist yet. Hash the exact artifact being published.
  [[ "$ZIP" =~ ^slot-v([0-9]{2}\.(0[1-9]|1[0-2])_(0[1-9]|[1-9][0-9]+))-h700\.zip$ ]] || exit 1
  version=${BASH_REMATCH[1]}
  asset() {
    local file=$1
    unzip -tq "$file" >&2
    jq -n --arg zip "$file" --argjson size "$(stat -c %s "$file")" \
      --arg sha "$(sha256sum "$file" | cut -d' ' -f1)" '{zip: $zip, size: $size, sha256: $sha}'
  }
  ultra=$(asset "$ZIP")
  core=$(asset "slot-v$version-core-h700.zip")
  # 26.12_01 reads current directly. New builds also select an edition in stable.
  current=$(jq -n --arg v "$version" --argjson ultra "$ultra" \
    '{version: $v, tag: ("v" + $v)} + $ultra')
  stable=$(jq -n --argjson current "$current" --argjson ultra "$ultra" --argjson core "$core" \
    '$current + {ultra: $ultra, core: $core}')
else
  # A site rebuild reads the manifest of the latest published release.
  curl -fsSL "https://github.com/$SLOT_REPO/releases/latest/download/versions.json" -o "$OUT"
  exit 0
fi

baseos_release() {
  gh release view --repo "$BASEOS_REPO" --json tagName,isPrerelease,assets | jq -e '
    select(.isPrerelease == false)
    | .tagName as $t | ($t | ltrimstr("v")) as $v
    | select($v | test("^[0-9]+\\.[0-9]+\\.[0-9]+$"))
    | [.assets[] | select(.name | test("^baseos-[a-z0-9]+-\($v | gsub("\\."; "\\."))\\.bosupd$"))] as $files
    | select(($files | length) > 0)
    | select(all($files[]; .state == "uploaded" and (.digest // "" | test("^sha256:[0-9a-f]{64}$"))))
    | {version: $v, tag: $t, files: ($files | map({
        key: (.name | capture("^baseos-(?<t>[a-z0-9]+)-").t),
        value: {name: .name, size: .size, sha256: (.digest | ltrimstr("sha256:"))}
      }) | from_entries)}'
}

if ! baseos=$(baseos_release); then
  echo "::warning::BaseOS metadata unavailable"
  baseos=null
fi

jq -n --argjson current "$current" --argjson stable "$stable" --argjson baseos "$baseos" \
  '{current: $current, stable: $stable} + (if $baseos == null then {} else {baseos: $baseos} end)' > "$OUT"
cat "$OUT"
