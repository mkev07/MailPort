# MailPort Connect UX specification

Status: proposed for 04A; not implemented or visually approved. The [Connect security contract](connect-contract.md) governs session behavior and takes precedence. Review the compact authorization window with the owner before changing the visual direction.

## Shape and entry

Start in a supported email client's onboarding or Add Account screen with **Continue with MailPort**. The client remembers the exact originating screen and focus target. It opens Vault, verifies the live peer and requests a session; a launch signal carries no account or credential data. Vault-first users can also initiate from the existing Transfer sidebar. Both directions use the same verified review and result rules.

Use Option A's compact native vault: account list and existing profile/passport card patterns, details area, familiar toolbar and Transfer panel. Reuse existing primary, secondary, cancel, inline error and status treatments. Allo is the interface typeface; follow the existing dark neutral design and accessibility settings. Show the trusted integration's app identity, not a name supplied by the request. This document proposes behavior, not a new visual direction or an assertion that existing preview code meets the contract.

## Client-first journey

1. **Start.** In the client, select **Continue with MailPort**. Show “Opening MailPort…” with **Cancel** while establishing the session. No account inventory is sent to the client during negotiation.
2. **Unlock and choose.** Vault comes forward. If locked, prompt for its normal unlock; after successful unlock continue the same still-valid request. The Vault-owned chooser displays verified client identity and the available accounts and profiles. Selecting a profile resolves to the actual ordered accounts; list those accounts, not just the profile name. Show the selection count and allow individual changes. Nothing is selected by implication unless the user explicitly selects it.
3. **Review and approve.** Show the exact selected accounts and scope: settings and required passwords for password accounts; OAuth accounts need separate sign-in in the client. State that the recipient can keep shared passwords and that provider revocation is needed to revoke them. Disable **Send accounts** with zero selections. Activate it to request native device-owner authentication; use only the approved OS fallback when biometrics are unavailable. After authentication, recheck the session, peer, unlock generation, selection and account revisions. A change returns to review and requires fresh approval. Send one package only after these checks.
4. **Return and finish.** After release, show **Sending…** / **Waiting for import** in Vault. Bring the originating client forward when possible, or offer **Open [client]**; keep the transfer status available in Vault. The client displays ordered per-account results and the next action. Completion returns to the originating onboarding or Add Account context, with saved accounts available there. A save is not proof of mail connectivity.

## States and recovery

| State | What the person sees and can do |
| --- | --- |
| First use / no Vault | Explain that Vault holds the accounts locally; offer **Open MailPort** or install/setup guidance if unavailable. After setup, start a fresh verified request; do not imply setup approved a transfer. Cancel returns to the exact client screen. |
| Locked Vault | Show normal unlock in Vault and identify the requesting app once verified. Cancel or failed unlock returns to the client; expiry or lock during review ends the request. A new request is required after expiry or lock. |
| No accounts or profiles | Say “Add an account in MailPort to continue.” Offer **Add account** and **Cancel**. Do not send an empty package. Resume only if the original verified session remains valid; otherwise start a fresh request and review. |
| No selection / large selection | Show count and selected account names in order; enable sending only for at least one account. Keep long addresses readable and support scrolling and keyboard selection for 100 accounts. Changes invalidate any prior approval. |
| Client or Vault missing, unsupported or unverified | Explain which app needs installation or a supported update. Never show an unverified identity as trusted or release data. Offer the separate **Use encrypted file** or manual comparison route where supported; entering it is an explicit choice and follows [file transfer](transfer.md), never a silent downgrade. |
| Declined authentication | Say “Approval was not completed. No accounts were sent.” Close the request and return to the client, with **Try again** available to start a fresh request and review. |
| Cancel, disconnect or expiry before release | End the request, clear temporary approval and show “No accounts were sent.” Return to the originating client screen. A retry creates a fresh session and requires review and approval again. |
| Release started or receipt missing, invalid or late | Show **Status unknown**: “Check [client] before trying again; accounts may have been saved.” Do not claim cancellation undid a transfer. Reconcile durable records in the client before any fresh retry; report conflicts for review and never overwrite automatically. Locking hides session results until unlock. |
| Mixed results | Show each approved account in selection order: **Saved**, **Needs sign-in**, **Failed**, or **Status unknown**. Summarize counts without implying every account succeeded. Explain safe recovery for failures, finish provider sign-in in the client and preserve saved rows. Reconcile uncertain records; retry only eligible unresolved items using a fresh request and approval. |
| All saved | Show **Import complete** and the saved count only after a valid receipt confirms durable storage. State “Mail connections have not been checked.” Use **Connected** only after the client actually checks server connectivity. |

## Focus, navigation and cancellation

- On entry, focus the Vault stage heading or unlock control; announce the verified app and purpose. Keep tab order logical through account selection, review, primary action and cancel. Use visible focus, accessible names, native controls where sufficient and no keyboard-triggered transition delay. Respect reduced motion.
- When advancing, focus the new stage heading; announce waiting and results through a polite status region. Put actionable errors in an alert and focus the affected control or error heading. Do not repeatedly announce progress.
- Escape or **Cancel** before release closes the active request, clears temporary state and returns to the originating client screen and invoking control. If that control no longer exists, focus the screen heading or a stable next action. In Vault-first flow, return focus to the Transfer trigger and preserve the ordinary vault view.
- During native authentication, honor the OS dialog's focus and cancellation behavior. On return, focus review and explain whether approval was declined or invalidated. After release, **Hide** only hides progress; it must not suggest cancellation. **Done** returns focus to the originating client context. Do not steal focus while a person is actively working elsewhere; provide an explicit return action if foregrounding fails.

## Readiness for implementation

- [ ] Owner reviews the compact authorization window and confirms the visual direction; no new visual direction is presumed approved.
- [ ] Verified Mac peer identity, supported update policy, bounded channel and timeouts are implemented and reviewed; unsupported platforms do not offer code-free Connect. The [contract](connect-contract.md) remains the authority for security and cleanup.
- [ ] Both initiation directions and every state above work with synthetic accounts, including selection/account changes, lock, expiry, decline, disconnection before and after release, and stale or missing receipts. Verify zero writes before release and no duplicate writes on reconciled retry.
- [ ] Test none, one, mixed and 100 accounts, long addresses, keyboard-only navigation, focus restoration, screen-reader announcements and reduced motion. Verify ordered results, OAuth sign-in, partial failure and truthful connectivity wording.
- [ ] Run paired Mac acceptance with a fresh tester without coaching and record build, app switches, interruptions and observed results. Independent security review and release acceptance remain separate; this specification alone proves neither implementation nor provider connectivity.
