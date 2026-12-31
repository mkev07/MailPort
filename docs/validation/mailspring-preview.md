# Mailspring integration preview

The local synthetic preview targets Mailspring commit
`0635d327398c8d97255660ae7b0011bf1e3fe4df`. The
[setup instructions](../../integrations/mailspring/README.md) explain how to
prepare a separate checkout and run the tests.

## Paired Mac preview, 2026-12-30

The two locally signed apps launched in visible windows. The running Vault
and receiver each matched the expected macOS signing requirement over their
Unix sockets. The opposite requirement failed for each. An unrelated local
process received neither a request nor a focus acknowledgement.

The `verified` UI test uses the receiver transport with a temporary verifier
pinned to the test process and the actual Mailspring onboarding renderer.
A first run closed before the expected frame. A diagnostic run and two
consecutive unmodified runs passed. A fresh checkout of the pinned commit also
passed the patched type-check and verified import. The returned outcomes matched the selected
order, the password account's encrypted credentials were read back, the OAuth
account required sign-in, and no code form appeared. File import, provider
sign-in handling and failed-write recovery passed in isolated profiles.

At this stage, live Touch ID approval, cold launch and receipt visibility
were pending. Later owner tests are recorded below. A saved record alone says nothing about IMAP or SMTP
connectivity. On 2026-12-08 the project owner confirmed two live test mailboxes
sent and received using the preceding code-based direct import.

## Earlier transfers and persistence

An earlier manual Vault-to-Mailspring transfer of two synthetic accounts
verified both comparison codes, macOS approval, selection, secure credential
read-back, cancellation of file dialogs and rejection of an expired request.
A separate running-app probe reproduced upstream configuration writes returning
without disk persistence. The older adapter made separate writes for credentials
and the account record. A failure of the second write could leave encrypted
credentials without an account.

The current preview writes the encrypted credentials, account record and account
version in a single replacement of `config.json`. The staging file is flushed
before replacement and the parent directory is synced where supported. A fresh
request can skip an exact persisted match and continue the import. Conflicting
credentials are preserved, and the preview rejects a stale credential snapshot
when another writer updates it during encryption. Older preview profiles with a
pending marker can recover a credential-only import through a new user-approved
transfer when both saved credentials match exactly.

The macOS synthetic UI checks cover a successful two-account import, a write
error and retry, process termination on both sides of replacement, recovery of a
matching legacy orphan, rejection of a conflicting orphan, and preservation of
another credential update during import. They check
persisted account records and encrypted credential read-back without printing
passwords. All seven also passed from a clean Apple Silicon macOS checkout with
independently installed dependencies using Node.js 22.22.3 and npm 10.9.8.
The upstream prebuilt Mailsync binary requires `mailspring` in its executable
path. A checkout without that name stopped during startup with exit code 2.

The mixed-transfer check verifies that the preview saves the password account
and displays the OAuth address under **Sign in separately**. The preview uses
that list for the current import screen. Provider sign-in happens through
Mailspring's regular account setup.
[Windows run with all eight scenarios](https://github.com/mkev07/MailPort/actions/runs/44751319648/job/136339646071)

All seven cases also passed on Debian 13 ARM64 in Docker with Xvfb, a D-Bus
session, and an unlocked GNOME Keyring. The clean install compiled SQLite with
Clang 19 for Electron 44.11.4 and used upstream's prebuilt Mailsync. Debian 12
could compile the SQLite module with Clang 16, but its glibc was too old for
that Mailsync binary and the app did not reach the import screen.

All seven cases passed on the GitHub Actions Windows Server 2022 runner at
`da72716`. The crash-after case verified that the restarted app could decrypt
the saved credentials and that a new transfer could resume without duplicating
the committed account. On Windows the preview waits for Chromium to write its
DPAPI-wrapped key before saving new encrypted credentials.
[Windows CI log](https://github.com/mkev07/MailPort/actions/runs/44730472305/job/136268617999)

## Mailspring 2.0 on macOS

The preview patch also applied to Mailspring 2.0 at
`0e97b0c354a0953d9d65fe8ad885973ff2fc9ec9`. On Apple Silicon macOS, the
synthetic UI harness verified a two-account import, separate sign-in handling
for an OAuth account, and recovery without duplication after the process
stopped following a committed write. The setup script still uses the earlier
baseline, which has broader recovery coverage.

### Live mail on macOS

On 2026-11-20, the project owner tested two MailPort-imported accounts in
the isolated Mailspring 2.0 preview on macOS. Mailspring synced existing mail
and received a new message sent from an external mailbox to both accounts.
The owner replied from each account in Mailspring and confirmed both replies
arrived in the external mailbox. This verifies live incoming and outgoing mail
for the two tested configurations. Restart persistence with these live accounts
was not reported.

## Direct handoff on macOS

The project owner confirmed starting **Open MailPort** in the Mailspring preview
and approving the import in MailPort Vault. The isolated Mailspring profile
contained four built-in sample accounts after the client quit. A fresh Electron
process using the Mailspring app identity verified both saved credentials for
each account through macOS secure storage. This exercises the direct handoff
without exchanging request or package files. The built-in samples use
placeholder servers, and this run did not check mail connectivity.

The encrypted file route also passed the two-account synthetic import check
with the same patched Mailspring checkout. The preview now permits real account
selection, but that updated direct handoff has not yet been validated with a
live mailbox. The default development build does not pin the receiving app's
code signature. A signing requirement can be configured for identity testing.

## Send and receive with controlled servers

The Mailspring preview on Debian 13 ARM64 imported two synthetic accounts,
restarted, and passed Mailsync's native IMAP and SMTP account check using
their saved credentials. The local SMTP fixture delivered a test message
from each account and Mailspring synced both messages sent earlier by
Thunderbird into the matching inbox database. The endpoints enforced IMAP
TLS and SMTP STARTTLS. The test CA was trusted inside the disposable Linux
container. The macOS engine rejected the fixture certificate when its CA
was absent from the system trust store.

Build the prepared Linux client from the committed preview, then pass that
image as the second argument to the [local mail harness](thunderbird-feasibility.md#send-and-receive-with-controlled-servers).

```sh
git archive HEAD | docker build -f integrations/mailspring/Dockerfile.local-mail \
  -t mailport-msp-fixture:local -
node integrations/thunderbird/local-mail/run.mjs /path/to/Thunderbird mailport-msp-fixture:local
```

Power loss, broader live provider compatibility, live OAuth sign-in,
distribution and independent security review remain unverified.

## Explicit pairing routes

Luna traced both entry points. Mailspring’s original **Open MailPort** action
used the manual endpoint regardless of Vault launch state. Its verified
invitation uses a separate channel. In Vault the previous link command could
fall through to manual pairing when no verified receiver was found, and could
report success while another request was pending. The screenshot does not
identify the initiating action. The earlier disconnect remains unresolved.

The updated Vault requests verified or manual mode explicitly. Verified
linking observes readiness from its own connection. It reports an unavailable
or untrusted receiver without opening a manual link. The manual panel is
labeled and cancelling returns to the destination chooser with the selection.
The source patch labels Mailspring’s manual entry **Pair with MailPort using codes**.

On Mac, the new duplicate and pending-request Rust regression passed. The
workspace tests, frontend build and format compatibility checks passed.
Synthetic Mailspring verified transport returned saved and pending OAuth
outcomes in selection order, and the two-account encrypted file check passed.
Those receiver checks used the prepared preview at `0635d327`. The updated
Vault bundle was built and development-signed against the existing signed
Mailspring preview and opened visibly. The Mailspring label is in the source
patch and needs a receiver rebuild. The owner test results follow below.

The first owner retry ran in an older Vault process that macOS had kept open.
After quitting that process and verifying the rebuilt Vault had a visible
window, the owner confirmed the retry worked. The owner tested the receipt, persistence and cancellation next.

Owner screenshots then confirmed the Vault's **Import complete** receipt showed
two saved rows and both accounts appeared in Mailspring. The screenshots do not
establish restart persistence or mail connectivity.

The owner quit and reopened Mailspring and confirmed both imported accounts
remained, with no duplicates. The owner checked warm launch and declined approval next.

With Mailspring already running, the owner reached native approval and
cancelled. Vault returned to the selection without feedback. The updated Vault
now shows **Transfer cancelled**, keeps the selection, and offers **Try again**
when the verified receiver is available. The owner confirmed the cancellation
status and reported that the Mailspring account list was unchanged. The owner then confirmed that retrying with
Mailspring open showed **Import complete**. The separate completion notification
and its **View** action have yet to be verified on this build.

### Milestone 1 completion checks

Rust regression tests cover a receiver that becomes ready after transient
startup failures, exhaustion followed by a fresh attempt, an immediate stop
on a peer verification failure, and duplicate or pending links. A browser
check of the Vault frontend supplied a synthetic completed receipt, collapsed
the Transfer sidebar and clicked **View** on the completion notification. The
sidebar reopened with the same receipt. This check simulated the native bridge.
The owner separately verified cold and warm Mac transfers, cancellation and
restart persistence with the signed local preview pair.


## Client-first Connect preview

The pinned Mailspring patch applies to a clean upstream checkout and passed
TypeScript. The Vault Rust suite passed, including versioned client-first
request parsing and rejection of an unsupported version. Vault's frontend
checks and the existing synthetic verified Mailspring receiver test passed.
The owner confirmed the signed client-first pair completed an import without
pairing codes and showed **Import complete**. Client-first cancellation, retry,
and the wider consent matrix remain open. Development previews continue to offer explicit
manual pairing and encrypted file import.


The owner confirmed client-first cancellation left Mailspring's accounts
unchanged. The preview then described a cancelled request as a connection
failure. The updated pair sends an explicit cancellation outcome on the
verified client-first channel before any package is released. Mailspring
shows **Transfer cancelled**, keeps the retry action available, and reports
an unexplained disconnect separately. The owner confirmed the updated Mailspring preview displayed **Transfer cancelled**.


Vault now reports **Status unknown** when a package write fails after
delivery starts or a valid receipt never arrives. For a retry receipt, Vault
preserves previously confirmed **Saved** and **Needs sign-in** outcomes and
rejects contradictory updates. A Rust regression test covers rejection and
successful reconciliation. The owner confirmed that locking Vault during client-first review cleared
the approval screen and Mailspring showed an interruption. The recipient
account list and a fresh retry after locking have yet to be confirmed.
Interruption after delivery starts remains open.


The owner confirmed Vault's post-unlock interruption toast could focus
Mailspring. The updated toast now offers **Try again** first. Vault uses
its verified invitation to request a fresh account review, and keeps
**Open Mailspring** available if the invitation fails. The owner confirmed the signed-pair retry worked from the updated toast.

Vault’s Transfer panel now links to the existing passport cards for the
exact accounts in the transfer. It adds password disclosure and sign-in
labels to the review. An automated frontend check with a simulated native bridge passed for an
empty selection, one selection, a mixed selection, a long address, reduced
motion, and 100 selected accounts. Keyboard activation focused the passport
card section. The approval command received the ordered selection and the
simulated receipt rendered 100 results. Signed-pair mixed acceptance remains
open.

The owner confirmed a signed mixed transfer saved the password account and
listed Gmail under **Sign in separately**. Mailspring now offers **Sign in
with Google** beside pending Google accounts and routes that action through
its existing Gmail setup. The synthetic provider test verifies that the
button appears and no Gmail credentials were saved before provider sign-in.
Live authorization and mail connectivity remain open.


The owner confirmed the Google sign-in action worked. No follow-up
mail connectivity check was reported. Vault also now uses a single
monotonic review deadline and rechecks it immediately before release.
The Rust regression checks an expired request, a near expiry, and the
maximum review window. After correcting the Mac’s app registration, the owner confirmed that
Mailspring opened the current Vault from a closed state and reached review
after unlock without pairing codes.

Rust socket-pair tests exercised the production receipt reader with a
disconnect, no receipt before timeout, a malformed receipt and a second
result after a final receipt. The first three left the result unknown.
The extra result did not replace the completed outcome. A synthetic frontend
check confirmed the same unknown state in both the Transfer panel and toast
without any completion heading. These checks used no live mail accounts.

### Mac acceptance recap

| Check | Evidence |
| --- | --- |
| Client-first launch, review and native approval | Owner confirmed warm and cold launch on the signed preview, a code-free import and a completion receipt. |
| Vault-first launch and restart | Owner confirmed both launch states and restart persistence on the Milestone 1 pair. The Connect retry uses this direction, and the owner confirmed it reopens review in Vault. |
| Cancel, lock and recover | Owner confirmed cancellation, the interrupted status after locking and a fresh review after retrying in Vault. |
| Mixed import and Google handoff | Owner confirmed a password account saved, Gmail was deferred and the Google action worked. The synthetic run checked no deferred credentials were written. |
| Expiry and receipt errors | Rust tests cover expiry, the maximum review window, disconnect, malformed and missing receipts, and ignoring later results after completion. The simulated Vault UI showed Status unknown. |
| Local persistence and recovery | The final synthetic Mac run passed verified transport, encrypted file import, provider sign-in, failed write, both crash points, orphan recovery, credential conflict and concurrent credential changes. |
| Signed bundle identity | Both current bundles passed strict signature verification, and the running Vault had its Connect socket open. |
| Unassisted usability and provider connectivity | No independent unassisted run, full accessibility pass, or new live mail connectivity result was recorded. |

These results combine owner tests on the named preview generations with
synthetic tests of the current code. They do not constitute a fresh
end-to-end run on the latest pair.
