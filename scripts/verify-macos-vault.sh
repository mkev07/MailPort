#!/usr/bin/env bash
# Verify a candidate ZIP using values from a trusted release record.
set -euo pipefail

if [[ $# != 4 ]]; then
  echo 'Usage: bash scripts/verify-macos-vault.sh ARCHIVE EXPECTED_SHA256 EXPECTED_TEAM_ID EXPECTED_VERSION' >&2
  exit 2
fi
archive=$1
expected_digest=$2
team=$3
version=$4
if [[ ! $expected_digest =~ ^[0-9a-f]{64}$ || ! $team =~ ^[A-Z0-9]{10}$ || -z $version ]]; then
  echo 'Invalid expected digest, Team ID, or version.' >&2
  exit 2
fi
actual_digest=$(shasum -a 256 < "$archive")
if [[ ${actual_digest%% *} != "$expected_digest" ]]; then
  echo 'Archive checksum mismatch.' >&2
  exit 1
fi

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
ditto -x -k "$archive" "$work"
app="$work/MailPort Vault.app"
requirement="identifier \"org.mailport.vault\" and anchor apple generic and certificate leaf[subject.OU] = \"$team\" and certificate leaf[field.1.2.840.113635.100.6.1.13] exists"
codesign --verify --deep --strict -R="$requirement" "$app"
if [[ $(/usr/libexec/PlistBuddy -c 'Print CFBundleShortVersionString' "$app/Contents/Info.plist") != "$version" ]]; then
  echo 'Bundle version mismatch.' >&2
  exit 1
fi
signature=$(codesign -dv --verbose=4 "$app" 2>&1)
if ! grep -Eq '^CodeDirectory .*flags=.*\(.*runtime.*\)' <<< "$signature"; then
  echo 'Hardened runtime is missing.' >&2
  exit 1
fi
xcrun stapler validate "$app"
spctl --assess --type execute --verbose=2 "$app"
echo "Verified MailPort Vault $version archive."
