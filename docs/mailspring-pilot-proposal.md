# MailPort Connect pilot proposal for Mailspring

Would the Mailspring maintainers be open to reviewing a macOS-only account
setup pilot? A patched development preview already lets users bring selected
accounts from MailPort Vault into Mailspring. The pilot would assess whether
the flow belongs in Mailspring’s account setup and what the team would need
to maintain it.

## Proposed experience

1. Choose **Continue with MailPort** in Mailspring’s account setup.
2. Review and approve the selected accounts in MailPort Vault.
3. Return to Mailspring to see which accounts were saved and finish any
   provider sign-ins. Both apps show the import result.

A saved account means the client recorded the settings and credentials.
Mailbox connectivity is a separate check. OAuth setup stays with the client
and its provider sign-in flow.

## Pilot scope and evidence

Start with disposable macOS profiles and synthetic accounts. Review the
client-first flow, cancellation, lock and retry, duplicate import, and recovery
from interrupted writes. Evaluate receipt feedback and a mixed selection that
includes an account requiring provider sign-in.

The pinned Mailspring development patch passed local type checking, SDK
import and recovery scenarios. The signed Mac preview also saved a test
account and returned a completion receipt to Vault. Independent walkthrough
and provider acceptance remain tracked separately. The SDK is private
during this evaluation.

- [Preview setup and pinned revision](../integrations/mailspring/README.md)
- [Connect contract](connect-contract.md)
- [SDK validation](validation/sdk-preview.md)

## Proposed maintenance responsibilities

| Area | Proposed owner |
| --- | --- |
| SDK contract, compatibility notes, fixtures and Vault approval | MailPort |
| Account onboarding, secure local storage and provider sign-in | Mailspring, subject to maintainer agreement |
| Signed peer identity, supported versions and regression checks | Agree jointly before a pilot in a regular build |
| Pilot availability and rollback | Maintain a feature switch. Agree on who disables it and how pending imports are reconciled. |

Before widening the pilot, agree on the supported Mac builds, who handles
reports on each side, and which failure scenarios block rollout. Ask the
maintainers where the entry point belongs, whether the proposed storage
integration fits their architecture, and how they prefer to review the patch.

This is a draft for review. Outreach, maintainer acceptance and shipped
support are separate milestones.
