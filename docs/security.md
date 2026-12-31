# Security model and review gates

## Assets and trust

Passwords, app passwords, addresses, usernames and server configuration are
private. A strong passphrase protects a stolen encrypted file against offline
access, subject to its entropy and the KDF cost. No server holds a recovery key
because this prototype has no server or recovery service.

The operating system, trusted vault process and its dependencies are trusted.
The selected receiving client necessarily gains selected credentials. An attacker
controlling the unlocked process, OS, debugger or approved client can read them.
This SDK is not a sandbox, phishing defense, OS keychain or trusted display.

## Vault format decision

Milestone 7 retains the v1 local vault format for this preview. It uses
scrypt with fixed parameters and AES-256-GCM. The reader caps encrypted
files at 4 MiB and checks the format, suite, and field sizes before deriving
the key. On an Apple M1 Pro running macOS 27.3, 12 release-build unlocks of a
small disposable vault took 61.3–63.7 ms, with a 62.0 ms median. This is a
local unlock measurement. Larger vaults and other Macs were outside this run.

A separate random data key could support multiple ways to unlock the same
vault and let users change the passphrase by rewrapping that key. Adding the
key hierarchy and switching to Argon2id would require a versioned format,
resource limits for untrusted parameters, and an independently reviewed
migration and recovery design. Revisit that decision after evaluating device
protection and recovery in 07C and 07E. Before replacing any vault in a future
migration, verify a recovery copy and exercise interrupted writes and rollback.
An older valid v1 file can still be opened with its passphrase.

### macOS quick unlock

Touch ID protects a copy of the master passphrase in the macOS Data Protection
Keychain. The entry is available while the device is unlocked, stays on that
device, and is bound to the current biometric enrollment. After authentication,
MailPort receives the passphrase to open the existing v1 vault. Separately, a
direct transfer can require local device-owner approval. Neither path stores a
MailPort vault key in the Secure Enclave.

The passphrase remains the fallback after an enrollment change, Keychain
item removal, or a move to a new device. A future device-bound wrapping key
would require a random vault key and an independently reviewable format that
supports both passphrase and device unlock. Keep the existing format and
Keychain flow for this preview.

### Backup and recovery

The v1 recovery path is a copy of the encrypted local vault and its master
passphrase. Keep the passphrase separately from the copy. A recipient-bound
transfer carries only selected accounts and cannot restore the vault's local
metadata. This preview has no independent recovery key.

A disposable copy restored accounts and metadata using the original passphrase
in a fresh temporary directory. The recovery test rejected a wrong passphrase
and a damaged copy while preserving the original. This was a file-level restore,
with no interaction with the active desktop profile.

## Privacy controls

- **Privacy mode** masks details on screen. Enable the name and photo options
  under Settings to mask those too. Lock Vault when leaving a shared device.
- **Profile pictures** are opt-in. Automatic lookups send an email address
  hash to Gravatar. The separate editor shares the address itself. Clearing
  the photo cache removes local entries. Gravatar controls any records it
  already received.
- **Transfers** give the selected client the settings and credentials needed
  to configure the selected accounts. To stop future use of an exported app
  password, revoke it with the provider. To stop use of a shared regular
  password, change it with the provider.
- **Transfer history** is local to the encrypted vault and stores summary
  counts and transfer outcomes for up to 100 entries within 90 days. An
  interrupted receipt can leave the import status unknown. Clearing history
  removes entries from the current vault. Older copies can still contain
  them. Clients can retain account settings and downloaded messages.

These controls protect the local encrypted vault and limit information shown
on screen. The unlocked process can read selected credentials, the receiving
client can retain shared credentials, and Gravatar receives data when invoked.
Touch ID protects a Keychain copy of the passphrase on this Mac.

## Threats handled locally

Authenticated encryption detects modified encrypted content. Version/suite checks
prevent silent downgrade. Fixed KDF parameters and input size limits constrain
individual untrusted files. Strict payload validation rejects unsupported fields
and insecure transport settings. SDK result errors omit adapter exception text
because those messages can contain credentials.

Host applications must still rate-limit unlock attempts and concurrent KDF calls,
limit input before reading entire files, avoid logging inputs, and secure file
permissions. Read/modify/write operations need atomic replacement and backup
policies. This library returns encrypted bytes and does not implement storage.

## Passwordless packages

[File transfers](transfer.md) bind selected accounts to a short-lived request
key. The user compares request and package fingerprints through trusted
displays. A cooperating receiver drops its key after successful import and
rejects replays. The current receiver drops its key on exit and keeps retry
progress for the lifetime of its process. There is no independent identity
attestation. A recipient that retains credentials can continue to use them.

## Verified Connect design

The [Connect v1 contract](connect-contract.md) defines peer verification,
Vault-owned approval, delivery and receipts for the planned Mac integration.
The [data flow inventory](connect-data-flow.md) records current retention and
access boundaries. The verified direct preview has separate local test coverage.

## Remaining threats and host obligations

- Offline guessing remains possible; use a strong, unique passphrase.
- An encrypted copy still needs its master passphrase. If the passphrase and
  any working quick-unlock method are both lost, MailPort cannot recover it.
- Encryption cannot detect replay of an older valid vault. Rollback protection needs trusted state outside the file.
- JavaScript strings and parsed accounts cannot be reliably wiped. Key/plaintext buffers are cleared on supported paths, but copies and runtime memory may remain.
- Summaries still reveal private addresses and display names; exclude them from telemetry.
- Approval in the reference API is caller asserted. Build consent UI in the vault's trusted process, then authenticate the receiving application before disclosing anything.
- Reimport behavior and partial persistence depend on the adapter. Use stable account IDs and secure credential-store updates.
- TLS configuration must be enforced by the client: verify certificates and hostnames, fail closed on STARTTLS failure, and never downgrade to plaintext.
- Hosts may target local/private networks. Future network validation and discovery features need an explicit SSRF and local network policy.
- Revoking vault permission cannot retract an exported credential. Revoke an app password or change it at the provider.

No network connections are made by the current SDK. The tests do not establish
provider compatibility, successful mailbox authentication, or safe OS storage.

## Release gates

Before recommending real credentials: independently review the cryptographic
format and implementation; verify cross-language vectors; implement secure local
storage and lock lifecycle; review the file transfer and any future direct transfer protocol;
exercise malicious recipient, replay, wrong-recipient and partial-failure cases;
and complete two real client integrations. Browser and native support each need
platform-specific review. Automated tests are evidence for the tested behaviors,
not a security audit.

### Dependency checks

The preview was checked with `npm audit` and OSV-Scanner against
`Cargo.lock`. The npm audit reported no advisories. Updating Hickory to
0.26.3, Tokio to 1.54.1, and rustix to 1.1.6 removed their reported entries.
A local DNS fixture verifies that account discovery still reads SRV and MX
records. The Rust scan still reports upstream maintenance notices and
RUSTSEC-2024-0429 in the Linux GTK/WebKit dependency chain. A locked Cargo
target review found `glib 0.18.5` on x86-64 Linux and no `glib` dependency on
Apple Silicon macOS or x86-64 Windows. The advisory lists `0.20.0` as the
first fixed version. Linux remains open pending an upstream dependency
update or a documented release decision. This check covers the named
advisory and the resolved dependency graphs for those targets.
[RustSec advisory](https://rustsec.org/advisories/RUSTSEC-2024-0429.html)

A subsequent Cargo Audit 0.23.0 run flagged nine vulnerability advisories.
Compatible lockfile updates advanced cookie, curve25519-dalek, serde_json,
url, zbus and zvariant. The rescan against the same advisory database flagged
zero vulnerability entries. Later compatible updates to field-offset,
pin-project-lite and the serde family removed all five yanked-package notices.
The current scan reports zero vulnerability entries and 12 warnings.
The rescan also retains the Linux `glib` warning and a `tao 0.35.3` warning
for an X11 startup failure. All three inspected target graphs resolve Tao,
and the cited issue concerns opening an X11 display. Resolve or document
these warnings for the intended Linux release.
[Tao advisory](https://rustsec.org/advisories/RUSTSEC-2026-0717.html)

## Desktop prototype

The Tauri backend owns vault file paths, unlocked account state and native export
dialogs. The frontend receives summaries and redacted account edit data, and sends
newly entered secrets over local IPC. No filesystem plugin is exposed to the UI;
there is no asset protocol exposing the application data directory. The production
CSP allows local bundled scripts and local Tauri IPC; account avatar images may
be loaded from Gravatar using an email-address hash. Window
capabilities apply to the main window only. Development source-picking tooling is
not included. The Rust master passphrase and account types clear owned buffers on
drop where supported; the frontend and crypto libraries may still hold copies.

This constrains accidental disclosure but is not a complete compromise boundary:
malicious code executing in the trusted webview can invoke its allowed backend
commands. Packaging integrity, dependency review, injection resistance and explicit
approval remain essential. The glass shell inherits macOS private API code and
ad-hoc signing defaults; production distribution needs separate decisions and
review. Never use the development build for sensitive credentials.
