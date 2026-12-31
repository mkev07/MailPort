#!/usr/bin/env bash
# Static checks for the documented development pair.
set -euo pipefail

if [[ $# != 2 ]]; then
  echo 'Usage: bash scripts/verify-macos-preview-pair.sh VAULT_APP MAILSPRING_PREVIEW_APP' >&2
  exit 2
fi
vault=$1
peer=$2
helper="$peer/Contents/Resources/mailport-verify-vault"

codesign --verify --deep --strict "$vault"
codesign --verify --deep --strict "$peer"
peer_signature=$(codesign -dv --verbose=4 "$peer" 2>&1)
peer_hash=$(sed -n 's/^CDHash=//p' <<< "$peer_signature")
if [[ ! $peer_hash =~ ^[0-9a-f]{40}$ ]]; then
  echo 'Could not identify the Mailspring preview signature.' >&2
  exit 1
fi
peer_requirement="cdhash H\"$peer_hash\""
if ! grep -aqF "$peer_requirement" "$vault/Contents/MacOS/MailPort"; then
  echo 'Vault does not contain the expected Mailspring preview pin.' >&2
  exit 1
fi
codesign --verify --strict -R="$peer_requirement" "$peer"

vault_requirement=$(strings "$helper" | sed -n '/^identifier "org.mailport.vault" and /p')
if [[ -z $vault_requirement || $vault_requirement == *$'\n'* ]]; then
  echo 'Could not identify a unique Vault requirement in the Mailspring verifier.' >&2
  exit 1
fi
codesign --verify --strict -R="$vault_requirement" "$vault"
echo 'Verified both signing requirements for the Mac development pair.'
