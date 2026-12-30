# Delegating MailPort work

**Start with [01A](../MILESTONES.md#01-mac-import-reliability).** Find where the
request switches to manual pairing. The screenshot shows the state, but the
action that produced it is still unknown. Keep this investigation on Mac.

The [milestone tracker](../MILESTONES.md) owns task status and acceptance criteria.
This guide contains reusable briefs, a file map and checks. Nothing here authorizes
publishing, signing, using a personal vault or contacting anyone.

## Dispatch one task

1. Choose one open ID whose prerequisites have passed. Check the milestone for
   owner decisions, platform restrictions and external dependencies.
2. Give the worker the exact row, revision, relevant files and previous evidence.
   Include local changes and required new files if working from a separate checkout.
   A commit alone omits uncommitted changes. Never include a vault or signing keys.
3. Assign one writer per file. The lead coordinates shared manifests, lockfiles,
   the Mailspring patch and the tracker. Use the smallest relevant test first.
4. Review the diff and the evidence. Run the combined checks on the integrated
   revision. Record the date, revision, result, evidence and next action in the
   tracker. Keep blocked or partially verified tasks open.

| Who | Best assignments | Escalate when |
| --- | --- | --- |
| Luna | Source tracing, inventory, documentation, fixture lists, evidence reconciliation | A finding needs a policy decision, credentials or runtime changes |
| Terra | A bounded implementation with regression tests, UI states, adapters, CI | A change crosses a trust boundary, changes the format or requires shared ownership |
| Lead | Protocol, consent, identity, cryptography, integration review, release coordination | Owner approval, external review or legal guidance is required |
| Owner or release operator | Private device approval, provider login, test mail, signing and publication decisions | A build or credential boundary is unclear |
| Independent reviewer | Security assessment and retesting against a fixed revision | Scope or shipped code changes |

Follow [project instructions](../AGENTS.md) and [Vault requirements](../apps/vault/AGENTS.md).
Use Factory Log for durable work. Read [DESIGN.md](../DESIGN.md) and the applicable
project design skills before UI changes. Use synthetic profiles, keep Vault credential
handling in Rust, and exclude account data from agent tools, screenshots, logs and URLs.

## First assignments

These three investigations can run in parallel. Return findings in the handoff
format below without changing files. Reuse existing [Mac evidence](validation/mailspring-preview.md)
and identify any missing observations. Avoid repeating a test already covered by
the same revision and scenario.

### 01A · Luna · Trace the unexpected code prompt

> Inspect the current local pair and source using the Trace scope below. Trace
> Mailspring Open MailPort through startDirect and the verified invitation.
> Trace Vault discovery, link and the directRequest.automatic UI branch.
> Compare each initiating app with the peer open, closed and already handling a
> manual request. Use only disposable profiles for authorized runtime checks.
> Return a small table of initial state, action, route, first divergence, file
> and line, observed or inferred, and missing proof. Record the early transport
> disconnect separately. If a live pair is unavailable, provide exact reproduction
> steps for the lead. Do not edit, sign, unlock or weaken identity checks.

### 02A · Luna · Inventory the merge

> Compare the working tree, including untracked files, with the current merge
> base. Group changes into independently reviewable commits and identify which
> helpers the paired build needs. Flag generated output, missing notices,
> unrelated edits and contradictory validation claims. Return paths and risks
> only. Leave the index, checkout and remote untouched.

### 03A · Luna · Map sensitive data

> Start with the Threats scope. Trace one selected password account and one
> OAuth account from unlock to receipt. Include unselected accounts, webview
> messages, network lookups, clipboard, caches, diagnostics and backups. For
> each boundary report data category, reader, lifetime, consent, deletion,
> evidence location and unverified assumptions. Use source only. Never inspect
> real user data. Send policy decisions to the lead.

### 01B · Terra · Once 01A has a reproduction

> Use the approved reproduction table and the MacTest scope. Add a failing
> fixture for each observed transition. Exercise startup, repeated clicks,
> cancellation and retry. Bound waits and clean up only your own processes and
> profiles. Report the first failing stage and elapsed time. Leave the protocol,
> signing configuration and product UI unchanged. Hand the failing test to 01C.

## Reusable brief

```text
Task and acceptance criteria — paste one row from MILESTONES.md.
Input — revision, required local changes, passed dependencies and evidence links.
Read — project instructions and the following files only as needed.
Write — list exact permitted files, or state read-only.
Check — named fixture or command and expected result, including failure behavior.
Safety — synthetic data only. No secret output, trust changes, publishing or merge.
Stop — report a missing dependency or decision before expanding scope.
Return — use the short handoff below. Leave tracker updates to the lead.
```

## Order and parallel work

1. Complete 01A–01E. After 01B the CI work in 02B can run alongside 01C if
   the fixture interface stays fixed. Finish 02C–02D before building on the baseline.
2. Agree on the trust contract in 03. After 03B, design 04A while the lead
   resolves identity. After 04A and 04B, separate the Mailspring patch in 04C
   from the Vault chooser in 04D. Integrate both before approval and results.
3. Prepare the storyboard after 04A. Record only after 04G. The demo can collect
   feedback before SDK publication, an external audit or additional OS testing.
4. Follow the tracker dependencies for 06–09. The SDK sample, recovery work
   and privacy review can proceed independently where files allow. Serialize
   Vault UI edits and reconcile the SDK contract before updating clients.
5. Assemble assurance and distribution evidence in 10–11. The update policy
   in 11B feeds the audit in 10D. Recheck affected artifacts after fixes.
   Decide launch in 12. Schedule 13 per platform and 14 only as optional research.

## File map

Paths are relative to the repository root. These are starting points for reading.
The brief must narrow the write scope. New design documents and fixtures should
have an agreed destination before work starts.

| Scope | Start here |
| --- | --- |
| `Trace`, `Link` | `apps/vault/src/App.tsx`, `apps/vault/src-tauri/src/direct_import.rs`, `integrations/mailspring/preview.patch` |
| `Identity`, `Consent` | `apps/vault/src-tauri/src/receiver_identity.rs`, `direct_import.rs`, `quick_unlock.rs` in the same folder, `integrations/mailspring/verify-vault.c` and the patch |
| `MacTest`, `MacProof` | `integrations/mailspring/check-import-ui.cjs`, [paired build guide](../integrations/mailspring/README.md#build-a-paired-local-preview), [Mac results](validation/mailspring-preview.md) |
| `Inventory`, `Review`, `Release` | Actual base and working tree, `README.md`, `apps/vault/THIRD_PARTY_NOTICES.md`, [release record](validation/macos-release.md) |
| `CI` | `.github/workflows/ci.yml`, `.github/workflows/mailspring-recovery.yml`, `integrations/mailspring/prepare-preview.mjs` |
| `Threats`, `Protocol`, `Assurance`, `Audit` | [Security model](security.md), [transfer](transfer.md), [format](specification.md), [reporting](../SECURITY.md), `docs/validation/` |
| `ContractTests`, `SDK` | `packages/sdk/src/` including `transfer-session.ts`, `import.ts`, `schema.ts` and entry points, `packages/sdk/test/`, `packages/vault-core/src/transfer.rs`, `scripts/check-compatibility.mjs` |
| `Sample`, `DeveloperDocs`, `SDKRelease` | `packages/sdk/examples/`, [SDK guide](../packages/sdk/README.md), `packages/sdk/package.json` and packed contents |
| `UXSpec`, `VaultUI`, `Results` | [Design brief](../DESIGN.md), `apps/vault/src/App.tsx`, `apps/vault/src/styles/vault.css`, receipt mapping in Vault and Mailspring |
| `Client`, `SecondClient`, `Providers` | [Mailspring](../integrations/mailspring/README.md), `integrations/thunderbird/`, [Thunderbird limits](validation/thunderbird-feasibility.md), [provider tests](validation/provider-acceptance.md) |
| `Crypto`, `Recovery` | `packages/vault-core/src/lib.rs`, `packages/sdk/src/vault.ts`, `apps/vault/src-tauri/src/vault.rs`, `docs/vectors/` |
| `Device`, `Lifecycle`, `History` | Under `apps/vault/src-tauri/src/` read `quick_unlock.rs`, `vault_lifecycle.rs`, `vault.rs`, `profiles.rs` and `lib.rs` |
| `Privacy`, `PrivacyDocs` | Under the same Rust folder read `avatar_cache.rs` and `discovery.rs`, then `apps/vault/src-tauri/capabilities/default.json`, Vault UI and [security model](security.md) |
| `Packaging`, `Update` | `apps/vault/src-tauri/tauri.conf.json`, `apps/vault/src-tauri/Entitlements.plist`, `integrations/mailspring/build-verifier.mjs`, `integrations/mailspring/package-mac-preview.mjs`, [release record](validation/macos-release.md) |
| `Demo`, `Outreach` | `README.md`, accepted 04G report, approved synthetic demo assets and disclosure limits |
| `Windows`, `Linux` | `apps/vault/src-tauri/tauri.windows.conf.json`, `apps/vault/src-tauri/tauri.linux.conf.json`, [desktop evidence](validation/desktop-prototype.md) |
| `Mobile`, `Broker` | [Research](research.md), [security model](security.md), approved protocol and current platform or provider documentation. Begin with a feasibility memo. |

## Mac acceptance matrix

These are proposed checks. Record each as passed, failed, blocked or untested
on a named pair of builds. **01E** tests the existing verified Vault-first path
and the explicit fallbacks. **04G** repeats those checks and exercises Connect
from both apps. The client-first target is new work.

| Scenario | Expected evidence | When |
| --- | --- | --- |
| Start in Vault, receiver open and closed | Verified app identified, selection preserved, no code, native approval and two ordered saves. Repeat both launch states. | 01E and 04G |
| Start in Mailspring, Vault open and closed | Continue with MailPort opens the correct Vault review. Return to the client after approval or cancellation. No extra pairing step. | 04G |
| Locked Vault, authentication unavailable or declined, lock during review | Unlock and approval remain distinct. Denied or stale approval releases nothing. Explain available recovery. | Both |
| Missing, untrusted or changed peer | Identify the failure, send nothing and never silently switch to manual pairing. | Both |
| Manual request already pending, two simultaneous requests or duplicate click | One active request owns its selection. Cancel restores the prior selection. No cross-request approval or duplicate writes. | Both |
| User chooses manual pairing or encrypted file | Both paths remain usable. Verify the intended recipient using the required comparison. Reject a mismatch or expired request. | Both |
| Disconnect, expiry or cancel before release | No account written. A fresh request succeeds. Capture the interrupted stage. | Both |
| Interrupt after save, lose receipt or restart | No false success or false failure. Check persisted state before retrying. Reconcile results without duplicate credentials or account records. | Both |
| Two password accounts | Check only the selected records and encrypted credential read-back. Verify **Import complete**, **View**, masked details and persistence after restarting the client. | Both |
| OAuth, failed write and retry | Show each outcome in selection order. Keep saved rows, retry only eligible rows, complete provider sign-in in the client. No password transfer for OAuth. | 04G |
| Fresh tester, keyboard and accessibility | Complete without coaching. Record elapsed time, app switches, unexpected prompts, focus recovery, masking and any point of confusion. | 04G |
| Live mail | Separately record provider sign-in, inbox sync, sending and receipt for each claimed configuration. Only the owner performs live operations. | 09D |

For each row use a disposable profile and a neutral account label. Compare before
and after counts. Include an unselected account to check exclusion. Separate
synthetic transport, visible UI, owner approval and provider evidence. A lost
receipt means the result is unknown until reconciled. A successful import alone
does not establish server connectivity.

## Checks to run when implementing

For an SDK change start with `npm run check --workspace @mailport/sdk`. For
combined MailPort changes run applicable checks from the repository root with
the locked dependencies installed. Stop at the first failure.

```sh
set -e
npm run check
cargo fmt --all -- --check
cargo test --locked --workspace
npm run check:compatibility
npm run vault:build -- --bundles app
```

The ordinary app build is unpaired by default. For live 01E or 04G use the
[paired build instructions](../integrations/mailspring/README.md#build-a-paired-local-preview).
Record both build identities and repeat pairing after receiver changes.
Never substitute a generic Electron identity or override verification to pass a test.

For synthetic receiver checks set `checkout` to an isolated
[prepared checkout](../integrations/mailspring/README.md#prepare-a-local-checkout)
at `0635d327398c8d97255660ae7b0011bf1e3fe4df` with its dependencies installed.
Use a checkout separate from any active owner session.

```sh
set -e
test -n "$checkout"
(cd "$checkout" && npm run typecheck)
cargo build --locked -p mailport-core --example compatibility
for scenario in verified success provider-sign-in write-error crash-before crash-after legacy-orphan credential-conflict credential-race
do
  env -u ELECTRON_RUN_AS_NODE node integrations/mailspring/check-import-ui.cjs "$checkout" "$scenario"
done
```

The Mac `verified` fixture uses a temporary verifier and the real onboarding
renderer. Touch ID, Vault UI, the installed pair and live mail need separate
evidence. For documentation alone check links, prerequisites and file scope.

## Short handoff

```text
ID and outcome — passed, failed, blocked or partial.
Revision and environment — include both app builds for paired checks.
Changed files or source evidence — paths and line numbers.
Verified — scenario, expected result and observed result.
Unverified — remaining checks, risk or decision required.
Next — one action and owner.
```

Use counts and neutral labels. Omit addresses, secrets, pairing codes, raw logs,
inbox contents, screenshots of real data and personal filesystem paths.
