# Connect data flow and trust boundaries

This inventory describes the local baseline merged in PR #7. The
[Connect contract](connect-contract.md) specifies the proposed behavior for
the next implementation.

| Boundary | Data and access | Retention and user control |
| --- | --- | --- |
| Vault file and Rust session | The encrypted file holds account settings and credentials. Rust opens the file and keeps unlocked account state. The local OS and trusted Vault process have access during use. | The vault persists until removed. Lock, timeout and process exit clear the session through the existing lifecycle. Independent copies persist until the owner removes them. |
| Vault webview | The trusted UI receives account summaries and redacted edit values. New credentials and the entered vault passphrase pass through the UI to Rust. The webview also holds the selected list, status and manual verification codes as needed. | UI state is transient. Lock and privacy mode clear transfer UI. Masking limits what the user sees on screen. It does not erase the underlying data or isolate a compromised webview. |
| Quick unlock | Opt-in Touch ID stores the passphrase in the macOS Data Protection Keychain with device-only access tied to biometric enrollment. Opt-in 1Password stores an encrypted reference and fetches the passphrase when invoked. | Disabling Touch ID deletes its Keychain entry. Disabling 1Password removes the stored reference. Unlock material is never a Connect payload. |
| Transfer and SDK | The verified channel carries a recipient request and receives an encrypted package after approval. The receiving SDK opens the package and passes selected account data to its adapter. OAuth accounts require client-side sign-in. | Request material is short-lived. The receiving process can retain credentials it legitimately received. Runtime copies of parsed data cannot be guaranteed to disappear immediately. |
| Mailspring adapter | The preview writes the account record and Electron safeStorage-encrypted credentials to its local profile. Mailsync can read configured credentials for server connections. | Account settings persist across restart. The client controls removal and secure storage. Changing an app password at the provider revokes future logins using that password. |
| Discovery | Vault queries the system DNS resolver and may request domain-level configuration over HTTPS from provider endpoints or the Thunderbird directory. It can validate an alias via TLS. These operations need the domain or hostname. | Resolver and remote service logging are outside Vault's control. Manual server entry is available. The final client still enforces mail server certificate and hostname checks. |
| Avatars | Vault can send a hash of the address and a network request to Gravatar. The service can associate the hash with a matching address. Local cache entries contain hashed keys and image data or a missing marker. | Current cache freshness windows are seven days for photos and one day for misses. Clearing the cache removes local entries. A remote lookup already made cannot be withdrawn. |
| Clipboard | Manual pairing actions read or write text codes on explicit user action. The system clipboard and any clipboard managers can read copied values. | The platform or clipboard manager controls retention. Verified Connect requires no clipboard access. Account passwords, passphrases and recipient private keys stay out of clipboard operations. |
| Logs and notifications | Vault and SDK should report stages and counts. Adapter errors may carry private data and need safe mapping. The Vault receipt may show account addresses inside the unlocked UI. | The application and OS control retention and notification visibility. Keep addresses, codes, frames, raw provider errors and credentials out of logging, crash attachments and system completion notifications. |
| Encrypted exports and backups | An exported transfer package is bound to the receiver request. Copies of the encrypted Vault or a receiving client's profile can also exist outside the app. | Export location is chosen by the user. Local deletion cannot remove copied files or OS backups. The current package flow does not provide a reusable backup or managed recovery service. |

## Requirements carried into implementation

- Keep password disclosure inside the verified and explicitly approved
  transfer. Treat clipboard, discovery and avatar requests as separate from
  Connect. Never place account identifiers or request material in launch URLs.
- Check privacy and lock behavior at the point where work completes, including
  stale responses after a session closes. Test with synthetic accounts only.
- Require the receiver to coordinate account and secure-storage updates.
  Reconcile interrupted writes and retain only the result information needed
  to distinguish saved, failed and unknown outcomes.
- Preserve explicit network controls during later privacy work. Document
  what discovery and avatar services receive and how users can clear local data.
- Review recovery, diagnostics, backup exposure, and release provenance before
  recommending use with primary credentials.

## Milestone 8 privacy inventory

| Surface | Current behavior | Open check or control |
| --- | --- | --- |
| Profile pictures | Automatic Gravatar lookups are off until enabled in Settings. When enabled, an eligible visible avatar can fetch on a cache miss. The fixed Gravatar HTTPS host receives the address hash. An explicit editor launch shares the full address with Gravatar and can refresh the photo. | Test the setting offline and after cache clearing. |
| Server discovery | DNS and HTTPS can run while setting up an account. Discovery uses account domains and candidate hostnames. Automatic HTTPS discovery connects directly to public addresses and refuses redirects. Enter internal server settings manually. | Address filtering passed local fixtures. Check certificate failures and the manual-entry UI fallback. |
| Transfer discovery | Vault checks for the local Mailspring preview when transfer UI needs it. Verified transfer uses local IPC. | Verify that locked and masked states suppress discovery and discard stale status. |
| Clipboard | Pairing codes are copied or pasted by explicit action. Verified Connect does not require either. | Verify clipboard operations are limited to explicit actions and that raw clipboard contents stay out of errors and diagnostics. |
| Cache and diagnostics | The cache shows local usage and has a clear action. A response started before clearing can no longer restore the cached photo. The app displays transfer receipts in the unlocked UI. | Cache deletion during a fetch passed a local fixture. Review error and diagnostic paths for personal data before exposing any report. |

This is a source inventory. Offline and consent acceptance remain open.

### Transfer history policy

History is descriptive. Current transfers are one-time shares,
including encrypted file handoffs. Import status does not establish a standing
grant or give MailPort the ability to revoke a credential in another app.

Store history inside the encrypted v1 vault payload with a default empty
list for existing files. Each entry can contain a local ID, timestamp,
transfer method, verified recipient label, and aggregate result counts.
Record only outcomes Vault can establish. Omit addresses, account IDs,
credentials, protocol identifiers, hashes, codes, and raw errors.

Keep the newest 100 entries within 90 days. History writes belong to
the current unlocked session. Clearing history must replace the active vault
with an encrypted copy containing an empty history. Older backups can still
contain older history. No history entry can authorize or resume a transfer.
The signed local preview exposes history under Settings. Automated checks
cover retention, encrypted reopen, backup and clearing. Live receipt behavior
across lock and restart, and visual and keyboard review remain open.

## Source references

- [Vault session, summaries and export](../apps/vault/src-tauri/src/vault.rs)
  [quick unlock](../apps/vault/src-tauri/src/quick_unlock.rs), and
  [desktop controls and clipboard](../apps/vault/src/App.tsx).
- [Native transfer](../apps/vault/src-tauri/src/direct_import.rs),
  [SDK session](../packages/sdk/src/transfer-session.ts) and
  [receiver storage and onboarding](../integrations/mailspring/preview.patch).
- [Discovery](../apps/vault/src-tauri/src/discovery.rs),
  [avatar cache](../apps/vault/src-tauri/src/avatar_cache.rs) and
  [current security assumptions](security.md).
