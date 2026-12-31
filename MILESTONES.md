# MailPort milestones

**Current work • 10 — Security assurance and 11 — Mac distribution preparation.**
Local preparation is underway while live walkthrough and provider checks are
paused. Open acceptance items remain tracked under their original milestones.

**Working plan • 30 December 2026.** This is the single checklist. Use the
[delegation guide](docs/delegation.md) for scopes, checks, prompts and handoffs.
Each open item is a proposed assignment. A release, public post, signing operation
or provider test still needs the applicable owner or release operator.

## What success looks like

A user chooses **Continue with MailPort** in a compatible email app. Vault
identifies the app, offers accounts or profiles, and shows exactly what it
will share. The user approves once per transfer. The email app reports each
result and finishes provider sign-in where necessary. Vault remains the place
to manage accounts. The regular SDK works without a MailPort cloud account.

**Trust boundary.** A password import gives the receiving app a reusable
credential. Removing a local permission cannot take that copy back. The
provider controls revocation. A saved account and a working mail connection
are different results. A separate broker is a research proposal.

| Decision point | Required evidence | What it permits |
| --- | --- | --- |
| [Mac proof](#01-mac-import-reliability) | 01–02 | A reviewed, merged baseline for further work |
| [Public demonstration](#05-public-demo-and-feedback) | 03–04, 05A–05B and owner approval | Show an isolated test-account demo and collect feedback in 05C |
| [Developer evaluation](#06-sdk-and-developer-onboarding) | 06 and the tested demo in 05B | Developers try a local sample with synthetic data |
| [Distributable test preview](#11-mac-distribution-and-maintenance) | 11A–11C, redistribution clearance and owner approval | Offer a signed test-data preview in 11D |
| [Everyday account recommendation](#12-launch-decision) | 12A–12C, including independent review and two client integrations | Recommend only reviewed builds, clients and providers |
| [Expansion](#13-other-platforms-and-clients) | Separate platform evidence | Add support one platform at a time |

The demo is the first public goal. A downloadable preview, an SDK publication
and a recommendation to use primary credentials are separate decisions.
Mac is the active platform. Existing CI can continue on other systems.

## Evidence carried forward

These checks apply to the builds named in their reports. Recheck a changed
flow before claiming the same result for a new build.

- [x] Earlier Mac direct import • On 8 December the owner imported two test
  accounts and confirmed both sent and received mail. Vault reported two saves.
  The restarted isolated profile retained three records in total.
- [x] Feedback implementation • The sidebar, persistent **Import complete**
  notification and **View** action exist locally. Visibility on the paired
  path still needs owner confirmation.
- [x] Paired Mac prototype • On 30 December both app windows opened. Running
  identities matched their expected requirements and rejected mismatches.
  The synthetic transport returned saved and OAuth outcomes in order. File
  import and failed-write retry passed. One early disconnect remains unexplained.
  See [Mailspring results](docs/validation/mailspring-preview.md).
- [x] Earlier distribution evidence • Apple Silicon revision `476efbc` passed
  [notarization and Gatekeeper](docs/validation/macos-release.md). The current
  locally development-signed pair needs its own distribution checks.
- [x] Earlier portability evidence • [Thunderbird](docs/validation/thunderbird-feasibility.md)
  exercised a privileged experiment. [Windows and Linux](docs/validation/desktop-prototype.md)
  have earlier file-flow evidence. Native AppImage desktop acceptance remains open.

The original tracker’s Mac validation and merge are 01–02. Security is split
across 03, 07, 08 and 10. Distribution is 11–12. SDK, provider and platform
work is 06, 09 and 13. Research in 14 does not block the first release.

## How to read an assignment

Each row gives **ID · suggested owner · scope · prerequisites · completion test**.
A prerequisite is a task ID. A plus means all listed tasks must pass. “Ready”
means there is no earlier task dependency. Honor the release and platform
decisions above. Scope names map to files in the [guide](docs/delegation.md).
The lead checks the box after verifying evidence and appends the date and
report link. Keep a failed or blocked row open and record the next action.

## 01 Mac import reliability

**Passed for the local Mac preview.** Source tracing found that Mailspring’s original **Open MailPort**
action started manual pairing. Vault could also fall through to manual pairing
when the verified receiver was unavailable. The screenshot’s initiating action
and the earlier disconnect remain unresolved. Vault now selects one explicit route.
See the [current Mac evidence](docs/validation/mailspring-preview.md#explicit-pairing-routes).

- [x] **01A · Luna · Trace · Ready** — Record a redacted route matrix for both starting apps, running and closed peers, and a pending manual request. Identify the first transition to manual mode or label it unresolved. Include the early disconnect as a separate observation.
- [x] **01B · Terra · MacTest · After 01A** — Add a failing regression for each reproduced transition. Record stage and elapsed time only. Cover startup readiness, duplicate clicks, cancel and retry. A timeout must identify the stage and clean up its own test profile.
- [x] **01C · Lead · Link · After 01B** — Fix request ownership and discovery for the existing flow. A verified choice cannot inherit another request or silently fall back to codes. Give unverified, unavailable and expired states distinct recovery actions. Re-run the failing cases.
- [x] **01D · Terra · VaultUI · After 01C** — Label manual pairing explicitly. Let the user cancel that request and return to the verified destination with the same selection. Keep the file action reachable. A verification failure must never authorize a transfer.
- [x] **01E · Lead + owner · MacProof · After 01D** — Repeat warm and cold Vault-first transfers on the same recorded pair. Verify no code, native approval, two saved rows, notification, **View**, restart and no duplicates. Decline once and confirm zero writes. Record any disconnects and rerun failures after a fix.

## 02 Review and merge the baseline

**Merged.** PR #7 landed on main at `d188ae3`. Thirteen hosted checks passed.
GitHub cancelled two Mac jobs before execution, and their equivalent checks
passed locally. The frontend built from the clean merged revision.

- [x] **02A · Luna · Inventory · Ready** — Inventory tracked and untracked files against the actual base. Group changes by purpose, flag generated data and licensing issues, and reconcile conflicting historical validation notes. Give the lead a proposed commit list.
- [x] **02B · Terra · CI · After 01B** — Add a Mac check for the pinned Mailspring patch, SDK bundle, type-check and disposable synthetic cases. Keep personal signing credentials out of CI. Verify failure on an unapplied patch and retain existing Windows recovery coverage.
- [x] **02C · Lead · Review · After 01E + 02A + 02B** — Review the full diff, clipboard handling, masking, download, lock behavior, license notices and signed pairing scripts. Verify a clean checkout, core checks and both fallback paths. Resolve findings or document blockers.
- [x] **02D · Lead · Release · After 02C** — When authorized, commit reviewed files, push, open the PR and merge after required checks and reviews. Record the merged revision and confirm a clean build from that revision. Keep unrelated work separate.

## 03 Connect security contract

**Design complete.** The [Connect contract](docs/connect-contract.md),
[data inventory](docs/connect-data-flow.md) and
[synthetic cases](docs/vectors/connect-v1-cases.json) define the Mac implementation
and what it must prove. The cases have been validated as data.

- [x] **03A · Luna · Threats · Ready** — Map data flows through Vault, webview, SDK, client, credential store, DNS, avatars, clipboard, logs and backups. For each, record data, retention, access and user control. Flag gaps against the current threat model.
- [x] **03B · Lead · Protocol · After 02D + 03A** — Specify a versioned request, one-time approval, expiration, cancellation, retry and receipt lifecycle. Bind approval to a verified app, live session and exact selection. Specify lock and disconnect behavior. Publish a state diagram and compatibility cases.
- [x] **03C · Lead · Identity · After 03B** — Decide how signed client builds, updates, key changes and withdrawn trust are handled. Document offline behavior, publisher verification and failure recovery. Reject generic runtimes and self-declared identities. Recheck the live peer before release.
- [x] **03D · Terra · ContractTests · After 03C** — Turn the contract into synthetic cases for unsupported versions, missing identity, mismatched selection, replay, expiry, cancellation and late receipts. A failed precondition causes zero writes. A lost receipt reports uncertainty.

## 04 MailPort Connect

**Target experience.** Start in the email client, choose in Vault, finish in
the client. Preserve Vault-first transfer for users already managing profiles.

The owner confirmed the client-first preview completed a Mac import without
pairing codes. It adds a dedicated verified
connection, starts with a fresh Vault selection, and rechecks the selected
account values after native approval. The full consent and result matrix, and
the compact chooser review, remain open. See the [interaction spec](docs/connect-ux.md).

- [ ] **04A · Terra · UXSpec · After 03B** — Map first use, locked Vault, no profiles, missing app, manual fallback, declined approval and mixed outcomes. Specify keyboard focus and the return destination. Review the compact authorization window with the owner before changing the visual direction.
- [ ] **04B · Lead · Link · After 03D** — Implement verified client-first initiation. A launch signal only opens Vault. Use the authenticated channel for sensitive data. Test both launch orders, one active session, expiry, a changed receiver and lock during approval.
- [ ] **04C · Terra · Client · After 04B + 04A** — Add **Continue with MailPort** to onboarding and Add Account. Use the verified request path on supported builds. Offer install guidance and clearly separate manual options. Cancelling returns to the previous client screen.
  - The [hosted macOS recovery job](https://github.com/mkev07/MailPort/actions/runs/53028190435/job/164197816053)
    passed the synthetic client-first cancellation case on `9ee774a`.
    Mailspring displayed cancellation, saved no accounts and sent no
    import receipt. This test uses a simulated native bridge.
- [ ] **04D · Terra · VaultUI · After 04B + 04A** — Build the Vault-owned chooser using existing profiles and passport cards. Show verified identity, count, actual selected accounts, password retention, OAuth exceptions and one approval action. Test none, one, mixed and 100 accounts, long addresses, keyboard and reduced motion.
- [ ] **04E · Lead · Consent · After 04C + 04D** — Enforce the displayed selection in Rust, revalidate after macOS authentication, and invalidate stale approvals. A missing biometric uses only an approved OS fallback. A changed or locked session requires fresh review.
  - A desktop Rust test now exercises the production approval guard. An
    unchanged selection can proceed. Declining approval, changing a selected
    credential, deleting a selected account, locking and reopening Vault,
    or allowing the session to expire during approval prevents release. Live authentication and
    changed-peer transport coverage remain open.
- [ ] **04F · Terra · Results · After 04E** — Reconcile ordered per-account results, preserve successes on retry and restore focus. Show **Saved**, **Needs sign-in**, **Failed** or **Status unknown**. Reserve **Connected** for explicit server evidence. Never claim delivery from a save.
  - Verified Connect receipts now retain ordered per-account uncertainty
    alongside confirmed saves and sign-in results. The synthetic Mailspring
    test sends one saved and one unknown outcome through its mocked native
    bridge. Vault's Rust receipt tests accepted the mixed result, rejected
    inconsistent counts, and retained legacy receipt support.
    The [hosted macOS recovery job](https://github.com/mkev07/MailPort/actions/runs/53013789126/job/164157864236)
    also passed the mixed-receipt scenario on `cfb46b2`. The
    [signed development pair](docs/validation/macos-release.md#current-walkthrough-pair)
    includes the fix and passed static signature checks. Native acceptance
    remains deferred.
- [ ] **04G · Lead + owner · MacProof · After 04F** — Run the complete two-direction acceptance matrix in the guide. Record time, app switches, code prompts, errors and recovery. A new tester must be able to finish the verified path without verbal guidance.

## 05 Public demo and feedback

**First public milestone.** Demonstrate real behavior with synthetic identities.
The [demo storyboard](docs/connect-demo.md) is ready. Recording and outreach are paused.
Do not expose a production inbox or imply upstream adoption.

- [x] **05A · Luna · Demo · After 04A** — Prepare a short storyboard, fictional profile and three feedback questions. Show the start in the client, approval, one saved result and one provider sign-in. Include the setup needed for the demo.
- [ ] **05B · Terra · Demo · After 04G + 05A** — Record the tested flow with synthetic data only. Review every frame for account details, notifications, codes, local paths and unrelated windows. State the tested OS, client build and limits.
- [ ] **05C · Lead + owner · Outreach · After 05B** — Prepare separate user and developer posts, a feedback channel and a pilot invitation. Publish only with explicit approval. Record whether testers finish unaided, where they stop and whether a client maintainer wants an integration trial.

## 06 SDK and developer onboarding

**Goal.** A developer should be able to evaluate MailPort without reading
the Mailspring patch or accessing a real mailbox.

- [x] **06A · Terra · SDK · After 03D** — Specify and implement a small typed client API for availability, request, cancellation and per-account results. Separate native peer authentication from portable transfer logic. Preserve current file APIs and Node/browser compatibility. A caller flag cannot grant trust.
- [x] **06B · Terra · Sample · After 06A** — Build a standalone synthetic receiver and adapter contract tests for durable save, conflict, interrupted write, duplicate retry, partial success and OAuth. Confirm no secrets in errors or telemetry. Run it from the packed tarball in a clean project.
- [x] **06C · Luna · DeveloperDocs · After 06B** — Write the quickstart, support matrix, security responsibilities and troubleshooting guide. Include required native setup and a minimal runnable example. Have a developer unfamiliar with MailPort follow only the guide and record friction.
- [ ] **06D · Lead · SDKRelease · After 06C + 04G** — Verify package contents, licenses, declarations, version policy, release provenance and client compatibility. Keep npm private while evaluating locally. Record the separate decision and authorization required for public publication.
  - Local package checks passed, including a clean-source rebuild and a signed
    Mailspring import. See [SDK validation](docs/validation/sdk-preview.md).
    Final acceptance remains gated on 04G. Public publication requires separate authorization.

## 07 Vault protection and recovery

**Goal.** Protect a copied file, a locked or shared device and a user who loses
access. Current encryption uses scrypt and AES-256-GCM locally, and HPKE for
the selected transfer. Mac quick unlock currently protects the passphrase in
Keychain. Hardware-backed vault keys are a proposed change.

- [x] **07A · Lead · Crypto · After 03B** — Review the current format and unlock cost on target Macs. Decide whether a versioned random vault key, passphrase wrapping and an Argon2id migration offer enough benefit. Record the decision, independent review needs, compatibility and resource limits before implementation.
- [x] **07B · Lead · Crypto · After 07A** — Implement only the approved format changes, or retain v1 with regression tests. Verify old reads, cross-language fixtures, tamper rejection, interrupted migration, rollback handling and a verified recovery copy before replacing any original.
  - Retained v1. The existing legacy, tamper, and atomic-write tests passed.
    A disposable recovery copy restored accounts and metadata, rejected a wrong
    passphrase and tampering, and left the original intact. See the
    [format decision and Mac timing](docs/security.md#vault-format-decision).
- [ ] **07C · Lead · Device · After 07B** — Evaluate Keychain and Secure Enclave protection for a device-bound wrapping key. Verify biometric enrollment changes, removal of quick unlock, device replacement, passphrase fallback and re-locking during approval. Document what the hardware actually protects.
  - Source review completed. Keep device-only Keychain quick unlock for v1.
    Live enrollment, removal, and replacement checks remain open.
- [ ] **07D · Terra · Lifecycle · After 02D** — Exercise idle timeout, pause, lock, sleep, wake, screen lock, user switch and concurrent unlock. Verify session cleanup, request invalidation, private file permissions and atomic recovery. Hand policy changes to the lead.
  - Automated macOS notification, session expiry, pause, lock generation, and
    file permission checks passed. Idle expiry now invalidates outstanding
    approvals even when the vault is unlocked again before the next status poll.
    Live macOS lock, sleep, and user-switch behavior still needs a disposable
    session. A concurrent passphrase unlock test passed against the desktop
    backend. Live Touch ID concurrency remains open.
- [ ] **07E · Lead + owner · Recovery · After 07C + 07D** — Decide on an optional user-held recovery key and encrypted backup. Keep backup distinct from a recipient-bound transfer. Restore a disposable vault on a clean profile, test wrong and lost recovery material, and explain unrecoverable cases before setup.
  - Keep v1 recovery passphrase-based and defer an independent recovery key.
    Restore passed using the desktop backend with a fresh disposable vault
    path and no quick-unlock state. An incorrect passphrase leaves the vault
    locked and both backup files byte-for-byte unchanged. The correct
    passphrase then restores the accounts and profile. Setup tells users to keep their
    passphrase because MailPort cannot recover it. Desktop UI restore remains open.

## 08 Security Center and privacy

**Goal.** Explain exposure and give users controls that have real effects.

- [ ] **08A · Terra · Privacy · After 03A + 02D** — Inventory and minimize network requests, Gravatar lookups, discovery, image caching, diagnostic data and clipboard use. Verify offline operation, consent, cache deletion, TLS errors and rules for local/private destinations with fixtures.
  - Source inventory recorded in [Connect data flow](docs/connect-data-flow.md#milestone-8-privacy-inventory).
    Automatic Gravatar lookups are now opt-in. The editor explains its
    separate email disclosure. Public address filtering and cache-clear
    races passed automated tests. A loopback fixture verified that HTTPS
    discovery rejects a plaintext response. A repeatable Mac loopback TLS
    test verifies rejection of an untrusted certificate and successful
    discovery when its CA is trusted by the test client. An earlier check
    confirmed an offline endpoint returns no settings. Full offline UI and live
    clipboard acceptance remain open. Source review confirms Vault reads and
    writes the clipboard only from the manual pairing buttons. Invalid pasted
    text is rejected with a generic message.
- [ ] **08B · Lead · History · After 07B + 03C** — Define minimal encrypted activity records, retention and deletion. Distinguish one-time shares from persistent grants. Test lock, restart, backup and erase. No credentials, codes, tokens or message content in history.
  - The [history policy](docs/connect-data-flow.md#transfer-history-policy)
    defines the fields and retention. Encrypted persistence, legacy reads,
    reopen, backup and clear passed automated tests. In a disposable Mac
    vault, a seeded entry displayed correctly, cleared through Settings,
    disappeared on lock and stayed cleared after restart. Locking during
    a live transfer remains open for history acceptance. A Mac backend
    regression test now verifies that a late receipt cannot update the
    encrypted history while locked or after reopening Vault. The earlier Mac
    preview walkthrough confirmed interruption and retry during client-first
    review.
- [ ] **08C · Terra · VaultUI · After 08A + 08B + 07E** — Show vault protection, recipient history, recovery readiness and privacy controls. Explain provider-side revocation for exported credentials. Test clear history, masking, keyboard, accessibility and offline states.
  - Settings now includes a Security Center with protection, photo controls,
    and encrypted transfer history. The disposable Mac UI check verified the
    clear confirmation, persisted deletion and masking of the fixture address.
    Keyboard-only and offline acceptance remain open. The Mac automation
    session timed out before keyboard navigation could be verified.
  - Clear-history confirmation now focuses Cancel on entry, returns focus
    to Clear history on cancellation, and moves focus to the history heading
    after a successful clear. Frontend checks and the native Mac debug build
    passed, including strict signature and bundle notice checks. All 43
    desktop Rust tests passed. A disposable DOM fixture with a mocked Vault
    bridge verified the three focus destinations. The full Mac keyboard-only
    walkthrough still needs runtime verification.
  - A second disposable DOM fixture verified opt-in avatar gating and the
    initials fallback on a failed lookup. The [Mac walkthrough](docs/mac-preview-walkthrough.md#check-privacy-and-keyboard-access)
    now includes native keyboard, offline and explicit clipboard checks.
- [x] **08D · Luna · PrivacyDocs · After 08C** — Reconcile the UI with observed data flows and write privacy, recovery and revocation guidance. Flag any claim that cannot be demonstrated, including blanket zero-knowledge or hardware-backed claims.
  - [Privacy guidance](docs/security.md#privacy-controls) and Security Center
    copy explain history retention, recovery and what provider-side revocation
    can accomplish. Frontend type-check and build passed. Live 08C acceptance remains open.

## 09 Client adoption and provider proof

**Goal.** Demonstrate that different clients can integrate safely. An SDK,
a patched preview, a supported client release and a provider login are
different kinds of evidence.

- [ ] **09A · Terra · Client · After 06B + 04G** — Port the Mailspring adapter to the documented SDK. Keep encrypted credentials and account records consistent across crashes, concurrent changes and restarts. Compare existing recovery cases and compile against a recorded upstream revision.
  - Rechecked the patched checkout at upstream `0635d327398c8d97255660ae7b0011bf1e3fe4df`.
    Type checking, SDK import, crashes before and after the write, and the
    credential race passed locally. A full rerun on macOS with the current
    SDK and Rust lockfile passed all ten import and recovery scenarios.
    Independent 04G acceptance remains open.
- [x] **09B · Lead · SecondClient · After 06B** — Recheck Thunderbird’s public account-creation API. Decide whether a reviewed privileged extension, an upstream change or another client is viable. Record permission, maintenance and distribution risks. Keep the existing Experiment isolated.
  - The disposable harness stopped at Marionette context setup on installed
    Thunderbird 160.0, before importing any accounts. Earlier ESR evidence
    remains recorded in [Thunderbird feasibility](docs/validation/thunderbird-feasibility.md).
    A signed Thunderbird 153.9.0 ESR bundle passed the offline XPI test from
    a temporary directory. The installed 160.0 and tested ESR accounts schemas
    both lack a public account creation method. Keep the privileged Experiment
    confined to disposable profiles pending a distribution decision.
- [x] **09C · Terra · SecondClient · After 09B** — Deliver the approved second integration in a disposable profile. Verify selection, credential storage, restart, duplicate handling, cancellation and controlled mail delivery. A mock adapter alone cannot close this task.
  - The packaged Experiment verified confirmation, saved two synthetic
    accounts, and read them back after restart on macOS with 153.9.0 ESR.
    A fresh run using the current SDK and Rust lockfile passed the packaged
    import and the separate recovery harness. Interrupted writes recovered
    without duplicate accounts or SMTP servers. The current ESR also passed
    loopback mail exchange after restart for both imported test accounts,
    using SMTP STARTTLS and IMAP TLS with saved credentials.
    The packaged ESR preview also passed explicit request cancellation:
    it cleared the code and download link, wrote no credentials, and
    supported a fresh request and successful import.
- [ ] **09D · Lead + owner · Providers · After 09A + 09C** — Run the [provider matrix](docs/validation/provider-acceptance.md) for each claimed client. Exercise password, revocable app password, Google and Microsoft sign-in, cancellation, restart, send and receive. The owner handles live sign-in and sending. Mark unsupported combinations explicitly.
- [ ] **09E · Lead + owner · Outreach · After 06C + 05C** — Prepare an upstream integration proposal and maintenance agreement. With authorization, seek a pilot in a regular client build. Track outreach, maintainer acceptance and shipped support separately. Claim official support only once it ships.
  - [Mailspring pilot proposal](docs/mailspring-pilot-proposal.md) drafted with
    scope, evidence, and proposed maintenance responsibilities. Outreach and
    maintainer agreement remain open. Live walkthrough is paused at the owner's request.


## 10 Security assurance and responsible disclosure

**Goal.** Supply reviewable evidence for the entire chain from unlock through
recipient storage. A model review cannot replace an independent security audit.

- [x] **10A · Luna · Assurance · After 03A** — Draft a release evidence index and private reporting procedure. Cover dependencies, supported versions, severity handling, response ownership, remediation, disclosure and incident notices. Confirm an actual private channel before advertising one.
  - [Evidence index and reporting procedure](docs/release-assurance.md) drafted.
    GitHub private vulnerability reporting was enabled and verified through
    the repository API. The maintainer notification rehearsal remains open
    under 10E before promoting the channel.
- [ ] **10B · Terra · CI · After 06D + 08D + 09A + 09C** — Add repeatable dependency, secret, license and artifact checks. Produce a dependency inventory, build provenance and reproducibility comparison. Triage advisories against shipped targets. Keep signing keys out of untrusted jobs.
  - Local npm audit and SDK artifact checks passed. CI now defines an npm
    SBOM, Cargo metadata and SDK package evidence job. A redacted Gitleaks
    scan of local Git history found no matches. A separate redacted scan of
    tracked and non-ignored untracked working-tree files also found no matches.
    CI now defines a checksum-pinned,
    redacted history scan and checks the contents of the Mac debug bundle notices.
    The hosted secret history scan passed. Final native artifact
    inventories remain open.
  - Target triage of RUSTSEC-2024-0429 confirmed affected `glib` in the
    Linux graph only among the three checked targets. A full Cargo Audit scan
    initially flagged nine vulnerability entries. The rescan after compatible
    updates flagged zero. Maintenance, yanked-package and Linux GTK/X11
    warnings remain tracked in [security notes](docs/security.md#dependency-checks).
  - CI now runs pinned Cargo Audit against the checked-in lockfile and retains
    its JSON report on success or failure. The exact audit command passed
    locally with zero vulnerabilities and 17 warnings.
  - Compatible updates cleared the five yanked-package warnings. The
    latest local scan reports zero vulnerability entries and 12 warnings.
    All 50 Mac desktop and core tests and interoperability checks passed.
  - The release evidence script now emits locked Rust dependency and declared
    license inventories for Apple Silicon macOS, x64 Windows and x64 Linux.
    All three inventories generated locally. Both GitHub Actions workflows
    passed local actionlint validation.
  - The [PR 8 release evidence job](https://github.com/mkev07/MailPort/actions/runs/52981017635)
    passed for candidate `376f897`. Its uploaded evidence includes the npm
    SBOM, three locked Rust dependency and license inventories, SDK package
    contents and reproducibility digest, and build provenance. The push and
    pull request runs produced matching lockfile and SDK package digests.
    The hosted Cargo Audit report recorded zero vulnerabilities, ten unmaintained
    dependency warnings, and two unsound dependency warnings.
  - The PR's hosted Windows and Linux native build jobs passed, and the
    [Windows synthetic Mailspring recovery job](https://github.com/mkev07/MailPort/actions/runs/52981017698/job/164039920947)
    passed. The downloaded Windows preview installer is an NSIS executable
    with SHA-256 `d2637a156910aa82560f050e1d848d0e5aa676161d0ed3146d7278dfa1d8df9d`.
    All eight bundled notices in the amd64 Debian preview matched their source files byte for byte.
    The Debian package SHA-256 is `0a9aed5922864885dec781fbe808417267433a9d1db7a8b551cb294165f7775a`
    and the AppImage SHA-256 is `0c2fb0c4f354f04370edd7627866d7fa5af4a9f66efcbaa231e5f41a10a766e1`.
    The [macOS native build](https://github.com/mkev07/MailPort/actions/runs/52981017635/job/164039921300)
    matched all eight bundled notices to their source files and passed 43
    Vault tests. The [macOS Mailspring job](https://github.com/mkev07/MailPort/actions/runs/52981017698/job/164039921433)
    passed all ten synthetic import and recovery scenarios. Final signed
    bundle reconciliation remains open.
  - GitHub cancelled the pull request's macOS Rust core job before any tests
    started because no hosted ARM64 runner picked it up. The
    [rerun](https://github.com/mkev07/MailPort/actions/runs/52981017635/job/164050058672)
    passed on the same candidate, with seven Rust core tests and the
    Rust/Node interoperability suite. All 17 checks passed for `376f897`.
  - All 17 checks also passed on `f3d3dca`, which adds the
    clear-history keyboard focus fix. The final macOS Rust core rerun
    passed seven tests and the Rust/Node interoperability suite after
    earlier cancellations caused by hosted ARM64 runner capacity.
  - All 17 checks passed on `cfb46b2`, which adds the approval and
    mixed-receipt regressions. The final Mac Node 22 rerun passed the
    SDK tests, Vault type check and frontend build.
  - All 17 checks passed on `a9f07dc`. The
    [macOS native job](https://github.com/mkev07/MailPort/actions/runs/53031693880/job/164209419142)
    matched all eight Vault notices and passed all 45 desktop tests,
    including the approval guard's idle-expiry case. The new Mailspring
    framework notices were verified in a separate local signed build.
  - All 17 checks passed on `58db32f`. The updated deployment target
    and archive verification are recorded in the
    [Mac release validation guide](docs/validation/macos-release.md#current-walkthrough-pair).
  - All 17 checks passed on `8d1fda8`. The
    [macOS recovery job](https://github.com/mkev07/MailPort/actions/runs/53036769334/job/164226222694)
    compiled the native verifier and checked its macOS 13.5 deployment target.
    Runtime acceptance on that OS version remains open.
  - All 17 checks passed on `eb9894c`. The [hosted release evidence](https://github.com/mkev07/MailPort/actions/runs/53051380582)
    matched the local Rust runtime inventories byte for byte for all three
    targets. The SDK file list, tarball digest and lockfile digests also
    matched. Final signed distribution inventory reconciliation remains open.
  - On `f3d3dca`, the [hosted Linux job](https://github.com/mkev07/MailPort/actions/runs/52987216022/job/164080109210)
    observed the AppImage open a visible Vault window from a live FUSE mount
    and initialize an isolated profile. The Debian and AppImage launch
    checks passed. The [hosted Windows job](https://github.com/mkev07/MailPort/actions/runs/52987230375/job/164060631325)
    installed the NSIS preview and observed an application window before
    uploading the installer. These cover hosted startup. Desktop interaction,
    native Connect and final distribution checks for those platforms remain open.
- [ ] **10C · Lead · Assurance · After 10A + 10B + 09D** — Freeze the review revision and scope. Assemble threat model, design decisions, compatibility fixtures, consent and recovery tests, native IPC, webview permissions, storage, updater and client evidence. Resolve internal blockers and list known limitations.
- [ ] **10D · Independent reviewer + lead · Audit · After 10C + 11B** — Arrange an external review with owner approval. Include the release and update path, both clients and relevant platform boundaries. Record scope, findings, affected builds, fixes, independent retest and remaining risks. Hold general release for unresolved critical or high risks.
- [ ] **10E · Lead + owner · Assurance · After 10D** — Publish an approved redacted report and remediation summary, verify the reporting channel, and rehearse a compromised-release response. Consider a bounty only with funded triage and a clear scope.

## 11 Mac distribution and maintenance

**Goal.** A tester can install a known build and verify what it supports.
An earlier notarized candidate does not cover the current pair.

- [ ] **11A · Luna · Packaging · After 02D** — Inventory private APIs, entitlements, bundled fonts, icons, Gravatar, framework licenses and Mailspring redistribution obligations. List required notices, source availability and approvals per artifact. Escalate unresolved licensing decisions.
  - [Mac packaging inventory](docs/validation/macos-release.md#current-packaging-review) drafted.
    Exact candidate entitlements, bundled notices and redistribution decisions remain open.
    A local debug Mac bundle contained all eight configured notice files,
    including byte-matched Paper Mono and Hugeicons licenses.
    The signed Mailspring preview now includes five notice files covering
    Mailspring, Electron, Chromium, MailPort, and bundled SDK dependencies.
    All five were verified in the rebuilt bundle. The rebuilt development
    pair passes both signature requirements. Redistribution approval and
    paired runtime acceptance remain open.
    The repeatable pair verifier accepted the current development pair
    and rejected the previous Mailspring preview signature.
- [ ] **11B · Lead · Update · After 03C + 11A + 06D** — Define supported signing identities, authenticated updates, key rotation, downgrade policy and recovery from failed updates. Test valid upgrades, mismatched versions, revoked identity and unavailable updates. Prefer manual signed releases until an updater is verified.
  - [Manual update policy and validation matrix](docs/validation/macos-release.md)
    drafted. The archive verifier accepted the earlier notarized candidate
    and rejected a wrong digest, wrong version and ad hoc signature.
    It also rejected a modified preview archive and the unmodified
    development-signed preview. Upgrade, rollback and signing identity
    checks on the final release candidate remain open.
- [ ] **11C · Lead + owner · Packaging · After 10C + 11B** — Build from a reviewed clean revision. Verify Developer ID, hardened runtime, notarization, stapling, Gatekeeper and archive digest for each distributable Mac artifact. Re-run first install, migration, Touch ID, cold transfer, receipt and uninstall with disposable data on a clean Mac profile.
  - Built a private Vault archive from a local Git snapshot. Developer ID,
    hardened runtime and all eight notices passed verification after
    extraction. Release review, notarization and runtime acceptance remain open.
  - Rebuilt after the lockfile updates and verified the executable contains
    the exact signed Mailspring preview requirement. Recorded the source
    snapshot and updated archive digest in the Mac release evidence.
- [ ] **11D · Lead + owner · Release · After 11C** — If authorized, distribute a limited test-data preview with install, removal, feedback and known-issue instructions. Confirm a fresh tester can complete the flow. Where redistribution is unresolved, offer only permitted artifacts and disclose the dependency.

  - [Mac preview walkthrough](docs/mac-preview-walkthrough.md) drafted for
    a first-time tester. Exact preview record and independent run remain open.

## 12 Launch decision

**Goal.** Make public claims a reader can verify against a versioned build.

- [ ] **12A · Lead · Review · After 10E + 11D** — Compare the final artifacts with the audited revision. Rebuild, sign and repeat affected tests after fixes. Obtain follow-up review for material security changes. Record the supported client, provider and OS matrix, open issues and go/no-go decision.
- [ ] **12B · Lead + owner · Release · After 12A** — With explicit authorization, publish the approved app, checksums, release notes, security guidance and support contacts. Publish the SDK only if separately approved. Verify downloads and installation from the public destination.
- [ ] **12C · Lead + owner · Assurance · After 12B** — Verify feedback triage, disclosure response and rollback ownership. Schedule dependency and compatibility reviews. Keep unsupported integrations and unaudited platforms labeled experimental. Update claims as support changes.

## 13 Other platforms and clients

**Deferred by owner preference.** Resume each target separately after the Mac
proof and an explicit platform decision. Rank the next target using demand.

- [ ] **13A · Lead + Terra · Windows · After 04G + 03C** — Choose the Windows identity and IPC model. Review DPAPI, Windows Hello and optional TPM protection. Test NSIS signing, ACLs, secure storage, account import, clock skew and recovery on the laptop. File-flow evidence alone cannot certify Connect.
- [ ] **13B · Lead + Terra · Linux · After 04G + 03C** — Decide supported desktops and how to authenticate receivers. Validate Secret Service, keyring failures, Debian and native FUSE AppImage launch with a complete graphics stack, file dialogs, lock and import. Retain manual-only support where peer identity is insufficient.
  - Keep master-passphrase unlock on every platform. Evaluate Windows Hello
    for Windows and a desktop-supported authentication flow with Secret Service
    for Linux. Verify behavior when the native service is unavailable.
  - [Desktop portability decisions](docs/desktop-portability.md) record the
    proposed Windows IPC model and Linux file-flow baseline. Both platform
    implementation and runtime acceptance remain deferred.
- [x] **13C · Luna · Mobile · After 06C** — Investigate iOS and Android sandbox, app-link ownership, credential storage, biometrics and provider restrictions. Produce separate feasibility decisions for each OS before scheduling implementation.
  - [Mobile feasibility](docs/mobile-feasibility.md) records separate platform
    decisions. Direct Connect stays deferred. Revisit a manual file-flow pilot
    after a recipient commits to supporting it.
- [ ] **13D · Lead · Review · After 12A** — Repeat the applicable security, provider, signing and clean-install checks for each new target once its platform work passes. Record its own version and support status. Do not hold an unrelated platform for another target.

## 14 Optional credential broker

**Research only.** Keep the core one-time import usable without a running
background service. Do not promise retroactive revocation of passwords.

- [x] **14A · Lead · Broker · After 03C + 06C** — Compare provider-supported delegated access with a local connection broker for clients that can use it. Document credential exposure, offline behavior, background availability, OS constraints, scope and revocation semantics. Decide whether to proceed.
  - [Research decision](docs/credential-broker.md). Keep client-owned OAuth and defer a broker until a supported client integration is available. The conditional prototype and audit remain deferred.
- [ ] **14B · Lead + Terra · Broker · After 14A** — Only after a positive decision, prototype one supported path using an isolated fixture. Verify exactly what the client receives, disconnect behavior and denial of future access after revocation. Keep provider tokens and reusable passwords out of the client for any brokered claim.
- [ ] **14C · Independent reviewer + owner · Audit · After 14B** — Review the new trust model separately, including misuse of authorized connections, denial of service and recovery. Require a separate release decision before enabling persistent access.

## Decision and evidence log

| Date | Item | Outcome and next step |
| --- | --- | --- |
| 2026-12-31 | 02D | PR #7 merged at `d188ae3`. Clean merged frontend build passed. |
| 2026-12-31 | 03A–03D | Connect design and 27 synthetic cases complete. Native and SDK behavior to be exercised as implementation lands. |
| 2026-12-30 | Baseline | Local paired preview and [synthetic evidence](docs/validation/mailspring-preview.md) exist. The owner saw manual pairing, so paired acceptance remains open. |
| 2026-12-30 | 01A–01E | Route trace complete. Vault routing and UI changes built locally. Duplicate and pending request regression, verified transport and file import passed. Owner verified cold and warm import, cancellation and restart. Startup regressions and the synthetic UI notification check passed. |
| 2026-12-30 | Planning | Prioritize the Mac demo. Defer other OS execution. Treat key migration, broker design, external commitments and release as decisions. First assignment is 01A. |

For every completed or blocked task add a row with its ID, tested revision or
artifact, evidence link and next action. Use synthetic labels and count-only
results. Do not paste credentials, verification codes, addresses or raw logs.
