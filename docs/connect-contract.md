# MailPort Connect security contract

Status: proposed v1 for the Mac integration. The paired Mailspring preview
establishes local transfer feasibility. Implementation and release checks
remain in the [milestone tracker](../MILESTONES.md).

## Scope

Connect is a one-time transfer between Vault and a supported local email app.
A client can request a session, cancel it and report outcomes. Vault owns the
account chooser, verifies the recipient and obtains consent. A launch signal
opens an app without carrying credentials, account identifiers, a request
key or approval. The same contract applies when either app starts the flow.

Manual comparison and encrypted files remain separate routes governed by the
[file transfer specification](transfer.md). Failure to establish a verified
channel returns an error. Users choose a separate route explicitly.

## Request and approval

| Item | v1 rule |
| --- | --- |
| Version | The invitation and the first channel message identify Connect v1. Reject unknown versions and malformed input before consent or release. The inner package keeps its existing format and version. |
| Identity | Both processes verify the live operating-system peer before accepting a request or returning data. Display identity from Vault's trusted integration configuration. Client-supplied names have no authority. |
| Session | One active consent session per Vault. Bind it to the live channel, the verified peer identity, the existing recipient request ID and key, and the current Vault unlock generation. A fresh request uses fresh receiver session material. |
| Lifetime | Limit startup and request reading separately. A request expires after at most 15 minutes from acceptance or at its declared expiry if earlier. Use elapsed time for the local bound. Retry with a fresh request after expiry, disconnect or restart. |
| Selection | Vault resolves and displays the exact ordered account IDs and approved field scope. Bind approval to the reviewed account values or revisions. Selection edits, account edits, peer changes, or a new Vault unlock invalidate that approval. |
| Consent | After review, require successful native device-owner authentication. Recheck all bound values and session state after authentication. Consume approval once, immediately before sending. Concurrent approvals cannot release a second package. |
| Payload | Share only the approved accounts and existing account configuration. Password accounts include the credentials required for setup. OAuth accounts include setup metadata and require sign-in in the client. Never export provider tokens, the vault passphrase, unlock keys or unselected accounts. |
| Limits | Keep the current inner input limits. Define bounded framing, exact message schemas and timeouts before implementing the outer channel. Reject unexpected types or state transitions. Never log frame bodies. |

The approved list is held by Vault. The client receives no vault account inventory during negotiation. Password recipients can retain the credentials they receive. Future
trust withdrawal stops new transfers, and credential revocation happens at the
provider.

## Channel messages

Each message has a version, a type, and an attempt identifier. The attempt
identifier is an opaque random value for a single verified channel. It
provides correlation. It does not confer trust. These are logical fields for
the native integration to encode within bounded frames.

| Type | Sender | Additional fields and acceptance |
| --- | --- | --- |
| Request | Client | Existing recipient request. Vault validates it before opening review and binds it to the attempt. |
| Cancel | Either | No account fields. Valid only on the current channel before release. Local cancellation can close the channel even when a message cannot be delivered. |
| Package | Vault | Existing encrypted package addressed to the request. Exactly one message after approval. No plaintext account fields in the envelope. |
| Receipt | Client | Ordered bounded outcomes for the package and matching request ID. Accepted once while waiting on the same live channel. |

Start the verified handshake on a channel with no prior approval. Negotiate
only versions that both sides explicitly support. Use a short startup
deadline and a separate read deadline before showing consent. The
implementation must document exact frame limits and timeouts and test their
edges before shipping. Time spent waiting for native authentication counts
toward request expiry.

## Session lifecycle

```mermaid
stateDiagram-v2
    [*] --> Requested: verify peer and validate request
    Requested --> Reviewing: unlock Vault and choose accounts
    Reviewing --> Authenticating: approve displayed selection
    Authenticating --> Reviewing: selection or account revision changed
    Authenticating --> Sending: recheck bindings and consume approval
    Sending --> WaitingForReceipt: package released
    WaitingForReceipt --> Reported: valid receipt for the active session
    Requested --> Closed: cancel, expire or disconnect
    Reviewing --> Closed: cancel, lock, expire or disconnect
    Authenticating --> Closed: decline, lock, expiry or peer change
    Sending --> Closed: cancelled before first write
    Sending --> Unknown: delivery may have started
    WaitingForReceipt --> Unknown: missing, late or invalid receipt
    Closed --> [*]
    Reported --> [*]
    Unknown --> [*]
```

- **Before release.** Cancelling, locking, expiring, or losing the peer closes
  the request and clears temporary state. No account data may be transmitted
  or saved for that request.
- **Once release starts.** A write can complete at the recipient even if Vault
  loses the channel. Any ambiguous write or lost result yields **Status unknown**.
  Closing or locking Vault clears sensitive UI state and blocks future sends.
  It cannot recall data already released. Require unlock before revealing any
  session result.
- **Retry.** Reconnect and obtain fresh approval for any new package. Before
  retrying an ambiguous transfer, the client reconciles its durable account and
  credential records. An identical saved account is recognized without duplicate
  writes. Conflicting records are reported for user review. A failed account
  cannot overwrite an existing account automatically.
- **Cleanup.** Clear ephemeral request and approval state on cancellation,
  expiry or restart. Remove transient buffers when no longer needed using
  the runtime facilities available. Avoid persistent credential copies outside
  the Vault and the authorized recipient's secure store.

## Results

The receiver reports ordered outcomes for the approved selection after it knows
the local result. Vault accepts only one final result on the verified session
that sent the package. Bind it to the request and attempt. Reject unrelated,
duplicate or late receipts. A receipt carries a bounded outcome per selected
account and derived counts. It carries no addresses, passwords, codes, raw
exceptions or provider responses.

| Outcome | Meaning |
| --- | --- |
| Saved | The client confirmed the account record and corresponding credentials are durably stored, or confirmed an identical record already exists. |
| Needs sign-in | The client must finish provider sign-in. |
| Failed | The client knows this account was not saved and can explain recovery using a safe reason code. |
| Status unknown | Vault lacks a valid receipt, or the client cannot determine whether a write landed. The user should inspect Mailspring before retrying. |

Use **Connected** only when the receiving app has checked server connectivity.
A save says nothing about sending, receiving or provider sign-in. A receipt
is a statement from the verified recipient. It cannot establish the behavior
of a compromised client.

## Mac identity and updates

1. Ship a reviewed local registry of permitted integration identities with
   Vault and a reciprocal Vault requirement with each client. Match platform
   signing requirements to the running process, using the kernel peer identity
   on the local channel. Verify the supported publisher and dedicated bundle
   identifier together. Reject generic runtimes and self-declared identities.
2. Keep the existing per-build pin for local previews. For released builds,
   define a narrow publisher and bundle requirement plus an explicit policy
   for accepted protocol and build versions. Treat updates as new peers.
   Recheck the live channel at approval and immediately before release.
3. Distribute registry and update policy changes through authenticated software
   updates. For rotation, explicitly approve the incoming identity and retain
   overlapping trust only for supported builds. Remove withdrawn identities in
   updated policy and invalidate any pending consent for them.
4. Offline decisions use the latest locally installed policy. The app cannot
   learn a new withdrawal while offline. Reject a peer when policy cannot
   establish support. Offer a supported signed update or the separately
   chosen file workflow. Never accept a requirement supplied by the peer.
5. The Mac registry is the v1 target. Other platforms need their own peer
   identity implementation and acceptance before offering code-free Connect.

## Compatibility and acceptance

| Case | Expected result |
| --- | --- |
| Supported paired apps, either initiation direction | Verified review, one native approval, ordered per-account results |
| Older client or Vault that supports only file or code mode | Explain the supported manual routes and let the user choose |
| Unsupported protocol or withdrawn identity | No review or release. Report the required update or alternate route |
| Disconnect during approval and reconnect | Invalidate old approval. Review the new verified session |
| Mixed password and OAuth accounts | Save eligible password accounts and report provider sign-in separately |
| Restart after ambiguous delivery | Reconcile existing records, classify unresolved outcomes and avoid duplicates |

The [synthetic acceptance cases](vectors/connect-v1-cases.json) define
expected outcomes for future native and SDK tests. See the [security model](security.md)
and [data flow inventory](connect-data-flow.md) for trust assumptions and release gates. The contract still requires implementation, paired Mac acceptance and
independent review before production use.
