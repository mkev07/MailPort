# Mailspring integration preview

This is a local developer preview for test accounts. It is independent of the
official Mailspring release. `preview.patch` contains changes against
Mailspring and is provided under Mailspring's GPL-3.0 license. The generated SDK
bundle includes MailPort and third-party dependencies; review their licenses and
attribution before distributing it.

## Prepare a local checkout

Install MailPort's dependencies with `npm ci`. Obtain a separate, clean
Mailspring checkout at commit `0635d327398c8d97255660ae7b0011bf1e3fe4df`.
On Windows, set `core.autocrlf=false` for the Mailspring checkout before
checking out that commit so the patch can match the upstream LF source.
Include `mailspring` in the checkout directory name. The upstream prebuilt
Mailsync executable checks its path and exits with code 2 if the name is
missing. Then run from the MailPort root:

```sh
node integrations/mailspring/prepare-preview.mjs /path/to/Mailspring
```

The script checks the exact commit and clean working tree, applies the preview
patch, and builds its local SDK bundle. It builds the bundle before applying the
patch and refuses to overwrite an existing bundle. If applying or copying fails,
inspect the checkout before retrying; it may contain a partially prepared preview.
The patch includes a test-only onboarding bypass for the explicit development
profile and the dedicated Mac preview. It disables automatic login-item changes
while the preview is enabled.
Use a dedicated Mailspring profile and test mailboxes when evaluating this integration.

Install dependencies from inside the Mailspring checkout. The clean macOS
setup used Node.js 22 and npm 10.9.8 for both the root install and the nested
install that runs during `postinstall`:

```sh
npx --yes --package npm@10.9.8 -c 'npm ci --no-audit'
```

Run the preview with a dedicated configuration directory:

```sh
env -u ELECTRON_RUN_AS_NODE npm start -- --mailport-preview --config-dir-path /tmp/mailport-mailspring-e2e
```

This starts a separate profile for synthetic password accounts. The file transfer route
checks both transfer codes. Both routes save each account record with its encrypted IMAP
and SMTP credentials in one configuration replacement. It does not test mail
server connectivity. Accounts that require OAuth appear under
**Sign in separately** for the current import screen. Add those accounts
through Mailspring's provider setup. The preview refuses conflicting accounts
and credentials.

### Direct import on Mac

In the paired **Connect** preview, open Mailspring's **Add Account** or first-run
setup and choose **Continue with MailPort**. Vault opens for account selection
and native approval. Mailspring finishes the import and displays the saved
count and any separate provider sign-ins. **Cancel** while waiting closes the
request. Mailspring shows **Transfer cancelled** for cancellation on either
side of the verified client-first flow. The Connect button requires a
matching paired Mac build.

To start from Vault:

1. Unlock MailPort and select the accounts in the account list.
2. Choose **Send to Mailspring**. A paired build shows **Verified on this Mac**
   when running, or **Installed on this Mac** if it needs to launch.
3. Review the selection and click **Send accounts**. Confirm with Touch ID
   or your Mac password. Mailspring can keep the credentials you share.
4. Check the result for each account in MailPort. **Saved** confirms local
   storage. **Needs sign-in** means you must complete provider setup in
   Mailspring. **Failed** means the account needs attention. **Open Mailspring**
   brings the preview forward.

In the ordinary development checkout, choose **Mailspring transfer options**
and then **Pair with a code**. Copy the **Request code**
from Mailspring into MailPort before approval. After approval, paste the
**Transfer code** into Mailspring and choose **Import accounts**.
You can also start this route from **Import from MailPort → Pair with MailPort using codes**
in Mailspring. The optional `MAILPORT_DIRECT_RECEIVER_REQUIREMENT` pin on
this route never removes the comparisons.

Use **Create import request** in Mailspring and **Export file** in MailPort
for the original encrypted file route. Each package belongs to one expiring
request. Downloading it does not create a reusable backup.

### Build a paired local preview

This pairing is for local development with an Apple Development identity.
It requires a prepared checkout with dependencies, executable `app/mailsync`,
the Xcode command line tools and Node 22.12 or newer. The packaging script
uses the pinned upstream build hooks, a separate app identifier, Electron
archive integrity checks and hardened runtime. It does not publish or notarize
the apps. The dedicated preview stores its data under
`~/Library/Application Support/org.mailport.mailspring-preview`.

From MailPort's root, set `checkout` to the prepared Mailspring directory.
Use the 40-character fingerprint of your Apple Development identity from
`security find-identity -v -p codesigning`. No private key is exported.

```sh
checkout=/path/to/Mailspring
export MAILPORT_DEVELOPMENT_IDENTITY='<Apple Development fingerprint>'
node integrations/mailspring/build-verifier.mjs "$checkout" \
  "anchor apple generic and certificate leaf = H\"$MAILPORT_DEVELOPMENT_IDENTITY\""
node integrations/mailspring/package-mac-preview.mjs "$checkout"
```

Copy the printed preview app into `~/Applications` without changing its name.
Rebuild Vault against that exact app after every receiver rebuild. Run these
commands in the same shell and stop if a check fails.

```sh
set -e
app="$HOME/Applications/Mailspring MailPort Preview.app"
codesign --verify --deep --strict "-R=identifier \"org.mailport.mailspring-preview\" and anchor apple generic and certificate leaf = H\"$MAILPORT_DEVELOPMENT_IDENTITY\"" "$app"
hash=$(codesign -dv --verbose=4 "$app" 2>&1 | sed -n 's/^CDHash=//p')
test "${#hash}" = 40
export MAILPORT_MAILSPRING_APP_REQUIREMENT="cdhash H\"$hash\""
npm run vault:build -- --bundles app
vault="target/release/bundle/macos/MailPort Vault.app"
python3 integrations/mailspring/sign-vault-preview.py "$vault"
codesign --verify --strict "$vault"
open "$vault"
```

The signing script uses an installed macOS development provisioning profile
that permits the Vault bundle, the selected signing identity and its Keychain
access group. Set `MAILPORT_VAULT_PROVISIONING_PROFILE` to choose a specific
profile. The profile must authorize the Mac running the preview. Keep the
profile and signing material out of Git. For a local paired preview without
Touch ID unlock, you can still sign with the standard development entitlements:

```sh
codesign --force --options runtime --timestamp=none --entitlements apps/vault/src-tauri/Entitlements.plist --sign "$MAILPORT_DEVELOPMENT_IDENTITY" "$vault"
```


The verified route uses a separate same-user Unix socket. Vault checks the
main process against its embedded requirement and Mailspring checks Vault's
identifier and certificate with a bundled native helper. Both use the kernel's
peer audit token. They check again at delivery. The receiver supplies its
one-use request over this connection. After local approval, Vault sends a
four-byte big-endian package length, the 19-byte package code, and the original
encrypted package. The SDK checks the code and request binding before saving.
The response carries counts and ordered outcomes without account identifiers.
Discovery alone cannot release credentials. Never pin a generic Electron
binary or accept a signing requirement supplied by a peer.


If a save fails while the request is still open, retry the same package after
resolving the storage error. After Mailspring restarts, create a new request and
export the same account selection again. An account counts as already saved
only when its record and both credentials match. The import leaves that account
intact and continues with the remaining accounts.

For profiles interrupted by an older preview, a new, approved transfer can
rebuild a missing account using the existing encrypted entries if both passwords
match exactly and the old pending marker is present. Other entries are preserved.
The old marker can stay in place. The current importer does not use it to block
the profile. See the [validation notes](../../docs/validation/mailspring-preview.md)
for the observed behavior and limits.

The client-first route uses a dedicated `connect-v1.sock` listener in Vault.
Mailspring launches Vault by bundle ID without a transfer payload, then
verifies the live Vault peer in its main process. It sends a version marker
and the existing framed request over the verified socket. Vault verifies the
Mailspring peer before accepting the request and rechecks it before release.
The Vault-first and manual routes keep their existing sockets.

## Synthetic UI checks

Close any other development preview running from the same Mailspring checkout.
Build the Rust sender with `cargo build -p mailport-core --example compatibility`.
Then run these checks from the MailPort root with the prepared Mailspring
checkout's dependencies installed:

```sh
for case in success write-error crash-before crash-after legacy-orphan credential-conflict credential-race; do
  node integrations/mailspring/check-import-ui.cjs /path/to/Mailspring "$case" || exit
done
```

In PowerShell, run each case and stop on the first failure:

```powershell
'success', 'write-error', 'crash-before', 'crash-after', 'legacy-orphan', 'credential-conflict', 'credential-race' | ForEach-Object {
  node integrations/mailspring/check-import-ui.cjs 'C:\src\Mailspring' $_
  if ($LASTEXITCODE -ne 0) { throw "Mailspring check failed: $_" }
}
```

On macOS, run `node integrations/mailspring/check-import-ui.cjs /path/to/Mailspring verified`
to exercise the authenticated transport. A temporary verifier on a private
test socket accepts the exact test runner. This exercises the real SDK,
onboarding renderer and credential read-back with synthetic data. It does
not drive Touch ID or the Vault UI.

Each check uses its own temporary profile. The crash cases kill only their own
Electron process just before or just after replacing the configuration file.
They relaunch Mailspring and complete the import using a fresh transfer.
On Linux, use a desktop session or a virtual display with an unlocked Secret
Service keyring. The preview rejects Electron's insecure fallback storage.
The pinned Linux ARM64 Mailsync download needs glibc 2.38 or newer. Debian 12
ships glibc 2.36, so use a newer distribution for that binary. When SQLite
must compile against Electron 44, set `CC=clang CXX=clang++` for the npm install
with a recent Clang toolchain.

## Credential read-back from the isolated test profile

Create two synthetic accounts in Vault using `sample1@example.com` and
`sample2@example.com`. Set both IMAP and SMTP passwords to
`PUBLIC-SYNTHETIC-PASSWORD-1` for the first account and
`PUBLIC-SYNTHETIC-PASSWORD-2` for the second. Import only those accounts into
the dedicated `/tmp/mailport-mailspring-e2e` profile, then run the following from the Mailspring
checkout, replacing the script path with the absolute path in your MailPort
checkout. It compares the synthetic credentials without displaying them:

```sh
env -u ELECTRON_RUN_AS_NODE ./node_modules/.bin/electron /path/to/MailPort/integrations/mailspring/verify-synthetic-credentials.cjs
```
