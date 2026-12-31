#!/usr/bin/env bash
# Run from the repository root after installing the locked dependencies.
set -euo pipefail

output=${1:?Usage: bash scripts/check-release-artifacts.sh NEW_OUTPUT_DIRECTORY}
mkdir "$output"
output=$(cd "$output" && pwd)
mkdir "$output/first" "$output/second"

npm sbom --package-lock-only --omit=dev --sbom-format=cyclonedx > "$output/npm-runtime.cdx.json"
cargo metadata --locked --format-version 1 > "$output/cargo-metadata.json"
for target in aarch64-apple-darwin x86_64-pc-windows-msvc x86_64-unknown-linux-gnu; do
  cargo tree --color never --locked -p mailport --target "$target" \
    --edges normal,no-proc-macro --prefix none --format '{p} | {l}' |
    sed -e 's/ (\*)$//' -e 's/ v\([^ ]*\) ([^)]*) | / v\1 | /' |
    LC_ALL=C sort -u > "$output/cargo-runtime-$target.txt"
done
npm pack --workspace @mailport/sdk --pack-destination "$output/first"
npm pack --workspace @mailport/sdk --pack-destination "$output/second"

first=("$output/first/"*.tgz)
second=("$output/second/"*.tgz)
test "${#first[@]}" -eq 1
test "${#second[@]}" -eq 1
cmp "${first[0]}" "${second[0]}"
tar -tzf "${first[0]}" | LC_ALL=C sort > "$output/sdk-files.txt"
for path in LICENSE THIRD_PARTY_NOTICES.md README.md dist/index.js dist/index.d.ts dist/browser.js dist/browser.d.ts examples/connect-receiver.mjs; do
  grep -Fxq "package/$path" "$output/sdk-files.txt"
done
if grep -Ev '^package/(dist/|LICENSE$|THIRD_PARTY_NOTICES\.md$|README\.md$|package\.json$|examples/connect-receiver\.mjs$)' "$output/sdk-files.txt"; then
  echo "Unexpected SDK package contents" >&2
  exit 1
fi
tar -xOf "${first[0]}" package/package.json |
  node -e 'if (JSON.parse(require("node:fs").readFileSync(0, "utf8")).private !== true) process.exit(1)'

{
  echo "Base revision: $(git rev-parse HEAD)"
  if [[ -z $(git status --porcelain) ]]; then
    echo "Working tree: clean"
  else
    echo "Working tree: modified"
  fi
  node --version
  npm --version
  rustc --version
  shasum -a 256 package-lock.json Cargo.lock "${first[0]}"
} > "$output/provenance.txt"
echo "SDK file inventory, private flag and repeated pack comparison passed"
