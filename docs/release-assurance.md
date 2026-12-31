# Release assurance

## Evidence index

| Area | Evidence | Release check |
| --- | --- | --- |
| Vault, consent and local transport | [Threat model](security.md), [Connect contract](connect-contract.md), [data flow](connect-data-flow.md) | Review the candidate revision, including native peer identity, permissions and lock behavior. |
| SDK | [Package and compatibility validation](validation/sdk-preview.md) | Rebuild from the release revision and record toolchain, lockfiles, package contents and digest. |
| Mailspring | [Preview validation](validation/mailspring-preview.md) | Record the upstream revision and the tested client build. Complete the independent walkthrough and provider matrix. |
| Thunderbird | [Feasibility and test evidence](validation/thunderbird-feasibility.md) | Track the privileged Experiment as a disposable-profile preview. Review redistribution and support before offering it. |
| Providers | [Acceptance matrix](validation/provider-acceptance.md) | List each tested client, platform, authentication type and mail result. Record unsupported combinations. |
| Distribution | [Mac release validation](validation/macos-release.md) | Verify provenance, identity, notarization, install and rollback on the exact candidate. |
| Dependencies | Root npm and Cargo lockfiles, [Vault notices](../apps/vault/THIRD_PARTY_NOTICES.md), [SDK notices](../packages/sdk/THIRD_PARTY_NOTICES.md) | Record an inventory per shipped artifact and triage advisories against the bundled versions. |

For each candidate, record its source revision, artifact digests, exact
supported builds, evidence owner, independent reviewer and unresolved issues.
Development previews provide local evidence. Release support is assigned to
a versioned artifact only after the release review.

## Repeatable package checks

After installing the locked dependencies, run from the repository root:

```sh
npm audit --omit=dev
evidence_dir=$(mktemp -d)
bash scripts/check-release-artifacts.sh "$evidence_dir/evidence"
```

The check records a lockfile-based npm SBOM, Cargo dependency metadata,
per-target Rust dependency and declared-license inventories, the SDK file list
and provenance. The Rust inventories cover the locked normal dependency graph
for Apple Silicon macOS, x64 Windows and x64 Linux, excluding host-side
procedural macros and their build dependencies. The check compares
two SDK packs from the same checkout, verifies both entry points and
notices are present, and checks that the package is private.

The [hosted release evidence job](https://github.com/mkev07/MailPort/actions/runs/52981017635)
uploaded the inventories and provenance for `376f897`. The push and pull
request jobs produced identical SDK package and lockfile digests. The
hosted redacted history scan passed. Cargo Audit reported zero known
vulnerabilities and 12 warnings. See the [milestone tracker](../MILESTONES.md#10-security-assurance-and-responsible-disclosure)
and [dependency triage](security.md#dependency-checks).

Reconcile the exact signed release bundles against their dependency and
license inventories, and repeat these checks on the final release revision.

To check the notices in a built macOS Vault bundle, run:

```sh
node scripts/check-vault-notices.mjs 'target/debug/bundle/macos/MailPort Vault.app/Contents/Resources'
```

The local debug bundle matched all eight configured notice files byte for
byte. Repeat this against the exact release bundle.

## Review handoff

The independent reviewer needs a clean source revision, exact artifact
digests, a versioned support matrix, and disposable setup instructions.
Include Vault unlock and recovery, transfer approval and cancellation,
recipient identity, receiver storage, webview permissions, and the proposed
manual-update procedure. Record each finding against the revision and the
specific affected builds. A fix needs evidence from the revised build and
an independent retest where the finding warrants it.

Before distribution, make sure the team can identify and suspend an affected
artifact by digest, deliver a private report to the response owner, and
communicate replacement instructions without sharing test credentials or
incident evidence. Rehearse this with a dummy artifact and a private test
report once the channel and its owner are confirmed.

### Candidate support matrix

| Surface | Evidence today | Before claiming release support |
| --- | --- | --- |
| Apple Silicon Mac with patched Mailspring | Signed local import and receipt. SDK, synthetic storage and recovery tests on the pinned checkout. | Independent walkthrough, current provider matrix and clean install of the exact signed pair. |
| Mac with Thunderbird ESR | Packaged Experiment imported synthetic accounts and retained them after restart in a disposable profile. | Review privileged access and redistribution. Verify the supported build and provider matrix. |
| Windows and Linux | Existing preview build and encrypted file-flow evidence. Master-passphrase fallback remains available. | Resume target-specific packaging, authentication and client acceptance after the Mac preview. |

Use the reviewed artifact and client versions in any public copy. General
distribution remains pending the independent review and release decision.

## Private report handling

The maintainer is the response owner until a backup is designated. Confirm
that GitHub private vulnerability reporting is enabled and that the maintainer
receives notifications before advertising the channel. The fallback in the
[security policy](../SECURITY.md) lets a reporter request private contact
without sharing details publicly.

On 31 December 2026, private vulnerability reporting was enabled for MailPort
and verified through the GitHub repository API. Notification delivery still
needs a private rehearsal.

1. Acknowledge receipt privately. Establish affected versions, observable
   impact and any immediate protective steps. Use disposable fixtures and avoid
   collecting credentials, vault files, transfer codes or mailbox contents.
2. Prioritize credible credential disclosure, unauthorized transfer, or a
   compromised release for immediate triage. Evaluate other reports by impact,
   required access and affected builds. Assign a remediation owner and agree
   on an update cadence with the reporter.
3. Contain affected distribution, fix the issue, and retest the affected
   flows. Record fixed and affected builds and have the reviewer verify
   material fixes before reopening distribution.
4. Coordinate disclosure with the reporter. Publish the affected versions,
   impact, fix, and user actions after review. If exposure includes an exported
   credential, direct users to revoke or rotate it with the provider.

For an incident involving a suspect build, preserve private evidence, identify
affected versions and digests, halt distribution, and verify the replacement
artifact before issuing an incident notice. The notice should identify who
needs to act and where to obtain the verified build.

### Local withdrawal rehearsal

A disposable directory served as a mock release index with a Vault archive
and an unrelated SDK artifact. The exercise identified the affected archive
by its reported SHA-256, withdrew only that archive from the index,
preserved the original bytes for private review, and verified the SDK
artifact remained available. A dummy replacement had a distinct digest.
The exercise did not use a production distribution channel. Hosted
withdrawal, private notification delivery and authenticated replacement
remain open under 10E.
