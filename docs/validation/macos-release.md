# macOS release candidate

The Apple Silicon candidate built from `476efbc` passed Apple notarization.
This build includes the updated DNS resolver, Tokio, and rustix.
The archived app was extracted into a fresh directory and passed strict
signature verification, stapled-ticket validation, and Gatekeeper assessment
as a notarized Developer ID app. The ZIP and its SHA-256 digest were generated
locally. Fresh-install runtime acceptance and public distribution are pending.

Build from a clean, reviewed revision. Use the local Tauri build, a Developer
ID Application identity in the signing keychain, and an authenticated
`notarytool` Keychain profile. The application bundle uses the
`org.mailport.vault` identifier and is meant for direct distribution.

```sh
npm ci
npm run check
npm run check:rust
npm run check:compatibility
cargo test --locked -p mailport --lib
APPLE_SIGNING_IDENTITY="<Developer ID Application identity>" \
  npm run vault:build -- --bundles app
```

Verify the hardened runtime signature before submitting. The
`Authority=Developer ID Application` line and the `runtime` flag should
both be present in the output.

```sh
app="target/release/bundle/macos/MailPort Vault.app"
codesign --verify --deep --strict "$app"
codesign -dv --verbose=4 "$app" 2>&1
ditto -c -k --keepParent "$app" /tmp/MailPort-notary.zip
xcrun notarytool submit /tmp/MailPort-notary.zip \
  --keychain-profile "<profile>" --wait
xcrun stapler staple "$app"
xcrun stapler validate "$app"
spctl --assess --type execute --verbose=2 "$app"
```

After the signed bundle is stapled and accepted by Gatekeeper, archive it
again so the distribution copy includes the ticket. Keep the candidate and
its digest together. Verify on a separate account or machine using the
[synthetic desktop acceptance checks](../../apps/vault/README.md#manual-acceptance-with-synthetic-data).
Developer ID signing and notarization establish distribution integrity.
Touch ID unlock and transfer approval also need to be exercised with the
final app identity and entitlement configuration.

## Current packaging review

| Artifact | Inventory | Release work |
| --- | --- | --- |
| MailPort Vault | Uses Tauri macOS private APIs for window presentation and bundles Allo, Sonner, the Tauri Clipboard Manager notices, Gravatar Quick Editor and app artwork. The entitlement file enables JIT and unsigned executable memory. The local Touch ID signing script adds the app identifier and Keychain access group from the development profile. | Review each private API and entitlement against the intended Developer ID build. Verify the exact bundle's notices, artwork rights, and the corresponding-source obligations documented for Gravatar. |
| Mailspring preview | Packages a pinned upstream Mailspring checkout with Electron, a native verifier, the MailPort patch and bundled SDK. Local preview signing establishes the paired test identity. | Inventory the actual bundle's framework notices, third-party components, upstream redistribution terms and branding before providing a binary to testers. |
| SDK tarball | Includes the MIT license and notices for bundled browser components. | Recheck the packed inventory from the approved release revision. Public SDK publication is a separate decision. |

The earlier notarized candidate and the local development-signed pair are
recorded as different artifacts. Verify signing, notarization, Gatekeeper,
and per-artifact license obligations on the candidate intended for distribution.

### Source inputs for redistribution review

- **Vault.** Retain the exact source revision, root npm and Rust lockfiles,
  the Tauri build configuration, and the inputs needed to build the bundled
  frontend. Record Gravatar Quick Editor 0.8.0 and its pinned source listed
  in the [Vault notices](../../apps/vault/THIRD_PARTY_NOTICES.md#gravatar-quick-editor).
  npm records that revision as the package's `gitHead`. The upstream
  [0.8.0 tag](https://github.com/Automattic/gravatar/tree/quick-editor-0.8.0/web/packages/quick-editor)
  is one commit later and changes only the Quick Editor package manifest
  from version 0.7.0 to 0.8.0. Include the release tag in the source record.
- **Mailspring.** Retain upstream revision
  `0635d327398c8d97255660ae7b0011bf1e3fe4df`, its GPLv3 license and dependency
  lockfile, the [MailPort patch](../../integrations/mailspring/preview.patch),
  build and packaging scripts, native verifier source, and the revision of
  the SDK copied into the preview. Document the sync engine source and build
  inputs for the exact engine bundled in the candidate.
- **SDK.** Retain the source revision, root lockfile, browser bundler and
  [SDK notices](../../packages/sdk/THIRD_PARTY_NOTICES.md) associated with the
  approved SDK tarball.

The signed development preview's `mailsync` matched the local staging
executable byte for byte after stripping signatures from temporary copies.
The signed engine SHA-256 is
`e9fcffeb76c05feaa57b479b07c4791d3ad54852d83e5c7389aae5144384151a`.
The pinned Mailspring checkout points to Mailspring-Sync revision
`8681eae1d217d993e4d4dc7de17ae8b91fc3da49`. That Git pointer identifies the
expected source. The pinned checkout's postinstall script resolves that
revision to the [upstream macOS archive](https://mailspring-builds.s3.amazonaws.com/mailsync/8681eae1/osx/mailsync.tar.gz).
A fresh download had SHA-256
`b6cb06025fdc6ddc69471759349dc4ad91f0c1c4d7b3be4fb81b3ef0d72c2ec5`.
Its universal x86_64 and arm64 executable matched the local staging input
byte for byte. This verifies the upstream artifact chain.

A clean export of the pinned sync-engine source built successfully with
Xcode 27.3 (27C47), the Release `mailsync` scheme, and universal
`ARCHS="arm64 x86_64"`. The local executable passed signature verification
and contained both slices. Its signature-stripped bytes differ from the
upstream release. This confirms source buildability. The upstream toolchain
and attestation still need confirmation for a reproducibility claim.

For the approved distribution artifacts, verify that recipients can obtain
the corresponding source and build instructions. Record clearance for
third-party branding and artwork separately. The development pair stays
local while those distribution decisions are open.

On 31 December 2026, a fresh local Apple Silicon debug Vault build passed
strict recursive signature verification and all eight bundled notices matched
their source files. The bundle identifier was `org.mailport.vault`, the ad
hoc signature had no Team ID, and the embedded entitlements enabled JIT and
unsigned executable memory. The Cargo.lock SHA-256 was
`d9ef17dc59e727bf830fe69474e99a0b080cfca37327227405888fa2fdad8aa1`.
Developer ID signing, notarization, and runtime acceptance are separate
checks for the distributable candidate.

## Local Developer ID build

A clean export of local snapshot `eca848bbceedc2f22628079b0e8711ddc6da985d`
produced a Vault-only Apple Silicon archive with SHA-256
`852af8bb6bc1583048f79f3b0c1341fef9ede5b0bc38ff431209385903793c2b`.
The extracted bundle passed strict Developer ID verification for
`org.mailport.vault` and Team ID `UYVH33TFF7`. The built app reported
hardened runtime, and all eight extracted notices matched their sources.
The shipping verifier validated the archive digest, expected Developer ID,
bundle version and hardened runtime, then stopped at stapler validation
because the archive has no notarization ticket. Gatekeeper acceptance and
testing with a paired Mailspring release build remain open.

A subsequent local Vault build used snapshot
`880c08b8b49b63ddf34357070fdb352216c6624d` and the updated Cargo.lock
with SHA-256 `4104f1473ef3701d5c9e2c6d884cccccd209d5db3bfc183f8863b179edd05754`.
The Vault executable contains the exact code-signing requirement for the
existing signed Mailspring preview. Developer ID, hardened runtime and
eight notices passed local checks. The ZIP SHA-256 is
`05d53dd78d58d6034a7531afa30ed81095761d96ac59a3ad5709a6f41ef44aa1`.
This was a static pair check. Signed runtime behavior, notarization and
distribution review remain open.

The later development pair uses the Mailspring preview with bundled
notices and a provisioned Vault built from local snapshot
`3ad9948aacb126db923d398d82a67d20a9dd1ade`. Both code signature checks
passed against the requirements embedded in the opposite app. The Vault
archive SHA-256 is `14418c2fef897d7c4bb6801f34ac10b7b50aebc5ab5a060f1b189cae5adc5bf7`.
This development pair is for the paused walkthrough. After hosted CI
passed on `376f897`, the archived Vault digest, both embedded signing
requirements, and all eight archived Vault notices were verified again.
The source comparison between the Vault build snapshot and the CI commit
showed changes only to documentation and the static pair verifier. The
archive still identifies the original build snapshot and has no runtime
acceptance evidence for this walkthrough.

The shipping verifier also rejected an incorrect ZIP digest, rejected the
development-signed archive at the Developer ID check, and rejected an
incorrect version on the Developer ID archive. With the expected digest,
identity, and version, the Developer ID archive reached stapler validation
and failed because it lacks a ticket.

### Entitlements in the development pair

The archived Vault main executable carries `com.apple.application-identifier`,
`com.apple.developer.team-identifier`, and `keychain-access-groups`, with the
app identifier and sole Keychain group scoped to
`UYVH33TFF7.org.mailport.vault`. It also enables
`com.apple.security.cs.allow-jit` and
`com.apple.security.cs.allow-unsigned-executable-memory`.

The paired Mailspring main executable enables
`com.apple.security.automation.apple-events`, `com.apple.security.cs.allow-jit`,
`com.apple.security.device.print`, `com.apple.security.network.client`, and
`com.apple.security.network.server`.

The four Electron helper apps, `mailsync`, and the native Vault verifier
carry the same five entitlements as the Mailspring main executable. The
five inspected native Node modules did not report entitlement plists.
Review the shared signing configuration before distribution, especially
whether the small Vault verifier needs the inherited Electron entitlements.

These values were extracted from the signed development bundles. Review the
entitlements of each executable, including helpers, in the intended
Developer ID distribution artifacts before approving redistribution.

### Walkthrough Vault from f3d3dca

A clean export of `f3d3dca` produced a fresh Apple Development Vault
paired with the existing signed Mailspring preview. Its archive SHA-256 is
`292b7dfc17f9b00e4c39bb2e5deedd0df751a7fb9acc1dc300a0d4b870830bb1`.
After extraction, both embedded code-signing requirements and all eight
Vault notices verified. This is the local walkthrough candidate with
the clear-history focus fix. Static verification ran on macOS 27.3 on
Apple Silicon. Both bundles reported Team ID `UYVH33TFF7`.

| Component | Bundle identifier | Version | CDHash |
| --- | --- | --- | --- |
| Vault | `org.mailport.vault` | 0.1.0 | `fc1180eca4a6af528f6c51c87bdf65f2ededdde3` |
| Mailspring preview | `org.mailport.mailspring-preview` | 1.26.2 | `bc7d9fac10a7f82b8e476777ba311ac87a3b1c74` |

Runtime acceptance and distribution verification remain open.

### Walkthrough pair from cfb46b2

Both Apple Development previews were rebuilt with the MailPort changes from
`cfb46b2`, which passed all 17 hosted checks. The Vault ZIP SHA-256 is
`ecfcb9f0b264136a02a75c87470f85c2cd00930aab807d891aab0182f9dc6e6b`.
After extraction, both embedded code-signing requirements and all eight
Vault notices verified. All five Mailspring notices matched their source
files byte for byte.

| Component | CDHash |
| --- | --- |
| Vault | `4e0f58a11ab3289f85b790fbf387b7c7294063f1` |
| Mailspring preview | `3fc268da2a4aa8f79bf69418a71863dd022363f5` |

The Mailspring ZIP SHA-256 is
`08ec6009b5392fedf5622cb7eb7f844953d0ecb5ca3ef97160931a71dbad73cf`.
Both pairing requirements verified again with both apps extracted from
their ZIP archives into a fresh directory.

This pair includes the approval guard, ordered mixed import results and
Mailspring focus fix. Live acceptance remains deferred.

### Native dependencies in the current development pair

The Vault executable's dynamic links resolve to macOS system frameworks
and libraries, including WebKit, LocalAuthentication and Security. The
Mailspring bundle contains Electron Framework, Mantle, ReactiveObjC and
Squirrel. Electron 44.11.4's notice HTML includes Squirrel. Packaging now
also stages the MIT notices from Electron's pinned
[Mantle](https://github.com/Mantle/Mantle/blob/2a8e2123a3931038179ee06105c9e6ec336b12ea/LICENSE.md)
and [ReactiveObjC](https://github.com/ReactiveCocoa/ReactiveObjC/blob/74ab5baccc6f7202c8ac69a8d1e152c29dc1ea76/LICENSE.md)
source revisions. A separate signed packaging run verified both additions
byte for byte and passed strict signature verification. The archived
`cfb46b2` development pair predates those two notice files. Both slices of the bundled Mailsync executable dynamically link
macOS system libraries and frameworks. This inspection covers Mach-O
linkage and framework packaging. Statically linked and bundled JavaScript
components still need reconciliation against their license inventories
for the distribution artifacts.

### Deployment target check

The archived development peer's verifier inherited macOS 27.3 from the
build host. A separate signed build pins the verifier to macOS 13.5 to
match Mailsync and declares 13.5 in the preview's Info.plist. Both fields
were verified after packaging, and the bundle passed strict signature
verification. Optional Mailspring local AI libraries in the Apple Silicon
bundle require macOS 14. Runtime acceptance on older macOS releases is
still open.

### Current walkthrough pair

The local development pair uses the packaging and verifier changes from
`287f929`. Vault was rebuilt against the updated Mailspring signature.
Both signatures and embedded pairing requirements verified after
extracting the ZIPs. All eight Vault notices matched their sources.
The Mailspring app declares macOS 13.5. All seven extracted Mailspring
license and notice files matched their packaging sources byte for byte,
including the pinned Electron and Chromium notices and the Mantle and
ReactiveObjC framework licenses. Redistribution review and runtime
acceptance remain open.

The signed sync engine in this archive has SHA-256
`84da2e82830bd271455b884fcbdeb5f696d8356aa1fc1dd705c2e76a9029d25f`.
It contains both x86_64 and arm64 slices. After removing signatures from
temporary copies, the binary matched the staging input from the upstream
artifact chain documented above.

| Archive | SHA-256 |
| --- | --- |
| `MailPort-Vault-dev-287f929.zip` | `dfcb7fa2a57da9c867e11ae5204ad95c0100242a2035d49e8ad2a1ec7aace8f4` |
| `Mailspring-MailPort-dev-287f929.zip` | `49d2b4173ad0b262a4b8a3c784660dc025024b309a787bc01402228f45225dbe` |

## Local manual signed-update policy (proposed)

**Status: proposal only.** MailPort currently documents building, Developer ID
signing, notarization, stapling, Gatekeeper assessment and local digest
creation. It does not document an implemented updater, update feed, authenticated
artifact service, automatic version enforcement, or a tested rollback path. The
following policy describes a manual workflow for future local validation; it is
not evidence that those controls exist or that users can obtain updates.

### Proposed operator policy

1. **Approve one exact candidate.** Build from a clean, reviewed revision and
   record the revision, build number, supported macOS range, bundle identifier,
   artifact filename and SHA-256 digest. The release operator verifies the
   artifact they intend to hand off, not a similarly named build.
2. **Use the production class of identity.** Sign the distributed app with the
   authorized Apple Developer ID Application certificate for MailPort and the
   hardened runtime. Record the certificate subject, Team ID, bundle identifier,
   designated requirement and certificate validity/expiry in the private
   release record. Never place the private key in the repository or artifact.
   A development or ad-hoc signature is not eligible for this update path.
3. **Authenticate the handoff.** Provide the notarized, stapled artifact and
   digest through an access-controlled channel whose account and transport are
   authenticated. Communicate the expected digest through that same controlled
   release record or another authenticated channel. A checksum downloaded
   beside an artifact from an unauthenticated location does not authenticate
   either item. Do not treat Gatekeeper alone as proof that the artifact is the
   approved MailPort release.
4. **Validate before replacing an installation.** On a clean test account,
   verify the digest, strict code signature, expected Developer ID Team ID and
   designated requirement, notarization ticket and Gatekeeper assessment. Then
   install and launch the exact candidate. Refuse an unexpected identity,
   invalid or missing ticket where required, digest mismatch, or unsupported
   version; retain the existing installation and report the failure.
5. **Handle compatibility explicitly.** Record the candidate's supported
   source and destination versions. Test the immediately previous supported
   version and any documented skipped-version path. A version outside that
   matrix must not be silently upgraded or downgraded: stop, preserve the
   current app and its user data, and require a separately reviewed migration
   or recovery procedure. Never promise that app rollback reverses vault data
   migrations.
6. **Keep a recoverable prior app.** Before replacement, retain the previous
   verified app bundle and its release record. Test restoring it by reinstalling
   the prior bundle and launching it. Do not overwrite or delete vault data as
   part of app rollback. If the previous version cannot read data changed by a
   newer version, treat rollback as blocked and use the documented data recovery
   plan; no such migration/rollback guarantee is currently established here.
7. **Respond to key loss or revocation.** Stop signing and distribution with a
   lost, suspected-compromised, expired or revoked certificate. Preserve the
   affected release records, identify artifacts signed by that identity, and
   assess whether Apple revocation or compromise status affects Gatekeeper
   acceptance. Do not relabel an old artifact or claim that a new checksum
   repairs its trust. Resume only with a newly authorized Developer ID identity,
   a freshly signed and notarized candidate, and a user-authenticated notice
   that identifies affected versions and the verified recovery channel. Existing
   manual distribution has no documented automatic trust-key rotation or
   revocation mechanism.

### Verify an archive locally

Take the expected digest, Team ID and version from the trusted release record.

```sh
bash scripts/verify-macos-vault.sh "$archive" "$expected_sha256" "$team_id" "$expected_version"
```

The verifier extracts into a temporary directory after the digest check,
verifies Developer ID and hardened runtime, and checks the stapled ticket
and Gatekeeper. It passed against the archived `476efbc` candidate and
rejected a wrong digest, wrong version and the ad hoc debug bundle.
With the `287f929` Vault preview, the verifier rejected a modified ZIP at
the digest check and the original ZIP at the Developer ID requirement.

### Proposed validation matrix

Record observed result, macOS version, hardware, source revision, artifact
filename and digest, operator, date, and evidence location for each run. Mark
untested rows **not run**; do not infer acceptance from build success.

| Scenario | Setup and action | Expected result | Current evidence/status |
| --- | --- | --- | --- |
| Current baseline | Inspect the documented candidate and the current build configuration. | Clearly distinguish the notarized candidate evidence from the present packaging configuration and any preview signature. | Earlier candidate's signing, notarization, stapling and Gatekeeper checks are recorded above. Fresh-install runtime acceptance and public distribution are pending. Current updater behavior is not documented. |
| Authorized identity | Sign a release candidate with the authorized Developer ID Application identity; inspect nested code and designated requirement. | Strict verification succeeds; Team ID, bundle ID and requirement match the release record; hardened runtime is enabled. | Proposed; verify for the exact candidate. |
| Wrong or ad-hoc identity | Substitute a different Team ID, development identity or ad-hoc signature. | Reject before install; preserve installed app and user data. | Verifier rejected the development-signed `287f929` preview and the ad hoc debug bundle. |
| Authenticated handoff | Retrieve the artifact and expected digest via the approved access-controlled channel. | Authorized operator can authenticate the source; artifact digest matches the separately recorded expected value. | Proposed; no authenticated public distribution is currently claimed. |
| Tampered or substituted artifact | Change one byte or replace the app after the digest is recorded. | Digest and/or strict signature verification fails; candidate is rejected before replacement. | Verifier rejected a copy of the `287f929` ZIP with one byte appended. |
| Notarization and Gatekeeper | Validate the stapled ticket and assess the extracted app on a clean supported Mac. | Stapler validation and Gatekeeper assessment succeed for the exact artifact. | Passed for the earlier Apple Silicon candidate described above; repeat for each candidate. |
| Fresh install | Install the exact approved candidate on a clean supported account. | App launches, reports the expected version and identity, and synthetic-data smoke checks pass. | Pending for the documented candidate. |
| Supported in-place update | Start at the immediately previous supported version and install the approved newer candidate manually. | App and synthetic data remain usable; recorded version and migration outcome match expectations. | Proposed; no update path or runtime acceptance is documented. |
| Unsupported source or skipped version | Start from an older, newer, or otherwise excluded version. | Stop without silently replacing the app or modifying user data; explain the supported recovery route. | Proposed; compatibility enforcement is not documented. |
| Interrupted update | Interrupt copying/installing before launch; then retry. | No partially trusted app is launched; prior verified app remains recoverable and retry is deterministic. | Proposed; no updater transaction behavior is claimed. |
| App rollback | Restore the retained prior bundle after an app-only update. | Prior bundle passes its original identity checks and launches when data compatibility permits; user data is not deleted. | Proposed; compatibility with any future data migration remains unverified. |
| Lost or revoked key | Simulate unavailable credentials in a disposable release environment; separately review the revoked-certificate response. | No signing with the unavailable/revoked identity; affected builds are identifiable; recovery uses a newly authorized identity and verified candidate. | Proposed; key rotation and revocation response are not currently documented as implemented. |

### Evidence required before adopting this policy

The operator should attach a per-candidate release record containing the source
revision, supported-version statement, signing identity details, notarization
and Gatekeeper results, artifact digest, authenticated handoff method, test
matrix results, rollback result and unresolved failures. Keep credential and
private-key material out of this record. Until these checks are completed for a
specific candidate, this section remains a proposal and does not authorize
publication or imply that an updater exists.
