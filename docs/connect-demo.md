# MailPort Connect demo

Show how someone brings several email accounts into an email app without
retyping server settings. Use the paired development previews on macOS and
describe Mailspring as a patched preview.

## Setup

- Use an isolated macOS user or test machine with a disposable Vault and
  Mailspring profile. Use the [paired Mac build instructions](../integrations/mailspring/README.md#build-a-paired-local-preview).
- Add a fictional **Studio** profile with two synthetic accounts. Use a
  password-based `studio@example.com` account with fixture credentials and
  an OAuth account such as `studio-google@example.com` with provider ID
  `google`. The latter represents a pending sign-in and will stay unsigned in.
- Use fixture mail servers if showing live connectivity. For this recording,
  stop at local save and pending provider sign-in. Record the OS and both
  build revisions in the caption.

## 40-second recording

| Time | Show | Caption |
| --- | --- | --- |
| 0–7 s | Mailspring Add Account, then **Continue with MailPort** | Bring your saved accounts into a compatible email app. |
| 7–18 s | Vault opens. Select both accounts and show the verified recipient and passport cards. | Review which accounts and settings you’re sharing. |
| 18–26 s | Click **Send accounts**, then approve with Touch ID. | Approve the transfer on your Mac. |
| 26–40 s | Show the saved result and Gmail under **Sign in separately**, with **Sign in with Google** visible. | One account saved. Gmail finishes through Google sign-in. |

Review the footage for personal notifications, addresses, lock-screen details,
credentials, pairing codes, local paths and unrelated windows. Keep the final
copy scoped to the Mac preview and its tested behavior.

## Feedback questions

1. How many accounts would you bring into a new email app, and what takes the most time today?
2. At the approval screen, what would you need to see before choosing **Send accounts**?
3. If you maintain an email client, what would you need from an SDK to try this integration?

## Local review cut

The 20-second local cut under `dist/connect-demo/` uses two stills. The
first shows the Vault review with a simulated native bridge. The second shows
the real patched Mailspring renderer after a verified synthetic import.
The receiver ran against upstream `0635d327` on macOS 27.3. The test
confirmed one local save and one pending provider sign-in. Both stills were
reviewed for personal data. This cut omits the native Touch ID prompt and
client-first launch. Those remain for the full paired recording.
