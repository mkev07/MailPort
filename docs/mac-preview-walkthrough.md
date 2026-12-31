# Mac preview walkthrough

Use this guide with an approved preview pair and its release record. The
record must specify the Mac versions, Vault archive checksum, version and
signing team, and the exact Mailspring preview paired with it. Use a disposable
macOS account and Mailspring profile with test mailboxes only.

The [current local development pair](validation/macos-release.md#current-walkthrough-pair)
uses MailPort revision `287f929`. Use the pair verifier in step 2 for
this development build. The release archive verifier in step 1 applies
to a notarized distribution build.

## Install

1. Verify the archives before extracting them. For the development pair,
   run `shasum -a 256 "$vault_zip" "$mailspring_zip"` and compare both
   digests with the preview record. For a notarized Vault release, use the
   [release verifier](validation/macos-release.md#verify-an-archive-locally)
   and the values from the preview record. Stop if verification fails.
2. Extract both apps into the test account's Applications folder. For the
   development pair, run
   `bash scripts/verify-macos-preview-pair.sh "$vault_app" "$mailspring_app"`
   from the checkout. Use the actual paths to the extracted apps.
   If a Mailspring binary is unavailable, follow the
   [local Mailspring build guide](../integrations/mailspring/README.md)
   to build and pair the previews.
3. Open Vault, create a test vault, and add two test accounts. Keep the
   test passphrase available for fallback. Touch ID quick unlock requires a
   build with the applicable Keychain provisioning.

## Run both transfer directions

1. In Mailspring, choose **Add Account → Continue with MailPort**. In Vault,
   choose the two test accounts, select **Send accounts**, and approve.
2. Confirm Mailspring shows both accounts and Vault shows the matching
   receipt. Quit and reopen Mailspring and check the accounts are still there.
3. Use a fresh Mailspring test profile for the Vault-first run. In Vault,
   choose **Link email app → Continue with Mailspring**. Select the same two
   accounts, choose **Send accounts**, and approve. Check the results in both
   apps. Repeat in the original profile and confirm that neither account is
   duplicated.
4. Start another request, cancel it before approval, and check both apps
   report cancellation. Repeat by locking Vault during review. Reopen Vault
   and retry. Record where recovery starts and whether the client changed.
5. For a test account that uses OAuth, verify the client offers its own
   provider sign-in. Test live mail delivery separately with the
   [provider acceptance matrix](validation/provider-acceptance.md).

The verified path should work without codes when the preview pair matches.
If a code prompt appears, record which app opened it and stop that run.
The manual pairing and encrypted file flows are separate test cases.

## Check privacy and keyboard access

1. After a successful synthetic transfer, open Settings and use only the
   keyboard to reach **Clear history**. Activate it and confirm focus moves to
   **Cancel**. Cancel and confirm focus returns to **Clear history**.
   Repeat and clear the history. Check that focus moves to the heading and
   the empty state survives a relaunch.
2. On the disposable Mac or VM, disconnect external networking. Unlock
   Vault, select a test account, and open the Security Center. With automatic
   photo lookups off, confirm initials show. Enable lookups for an uncached
   test account and confirm initials remain and the account details are usable.
   Restore the original network connection after the check.
3. In the disposable session, place a harmless marker on the system clipboard.
   Open manual pairing and confirm the request field stays empty. Choose
   **Paste request code** and confirm the generic invalid-code message.
   Copy a fresh synthetic request code from the peer, paste explicitly, and
   verify that the field accepts it. After sender approval, use **Copy
   transfer code** and paste into the disposable receiver to verify the code.
   Record the outcomes without recording the clipboard contents.

## Report and remove

Record Mac and client versions, direction, time to completion, app switches,
prompts, and the visible outcome. Report unexpected behavior through the
preview coordinator. Keep addresses, passwords, codes and vault files out
of reports. Use the [security policy](../SECURITY.md) for private security
reports.

In the disposable account, turn off Touch ID unlock in Vault if it was
enabled, then quit both apps. Remove the preview bundles and disposable
Mailspring profile. Remove the disposable Vault data only after confirming
it contains test data alone. Removing the app bundle by itself preserves
its encrypted data.
