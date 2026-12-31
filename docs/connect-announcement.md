# MailPort Connect announcement drafts

These drafts describe the patched macOS Mailspring development preview. They do
not announce an official Mailspring integration or an independent security audit.
OAuth accounts still require sign-in through the email client's provider flow.

## User draft

**Bring saved accounts into an email app with MailPort Connect**

MailPort Connect lets you review selected saved accounts in MailPort Vault and
approve their transfer to a compatible email app on your Mac. In the patched
Mailspring preview, a password account can be saved while a Google account is
listed for separate sign-in. Finish Google setup in Mailspring; MailPort does
not transfer provider tokens or complete OAuth for you.

This is a patched Mac development preview, not an official Mailspring feature.
The recorded checks cover the local transfer and account setup flow. They do
not establish current live provider connectivity for this preview.

**Feedback questions**

- Which accounts would you want to bring into a new email app, and what takes the most time today?
- Before approving a transfer, what account details or explanation would help you feel comfortable?
- Was it clear which accounts were saved and which still needed provider sign-in?

**Pilot invitation**

We’re inviting a small group of Mac users to try the patched preview with
disposable test accounts and share feedback on setup, consent and recovery.
Please don’t use a primary mailbox or send real credentials as feedback. Reply
if you’d like to join; pilot access and timing will be coordinated privately.

## Email-client maintainer draft

**Subject: Pilot invitation: review MailPort Connect for a Mac email-client preview**

MailPort Connect is a user-approved local transfer flow for selected account
configuration from MailPort Vault to a compatible email client. We have a
patched Mailspring development preview on macOS. Its recorded checks cover
client-first launch, native approval, transfer receipts, cancellation and retry,
persistence and recovery cases, plus a mixed password/OAuth flow. The password
account can be saved; OAuth accounts remain pending until the client completes
its own provider sign-in.

This is a development patch, not an official Mailspring integration. The
validation combines owner checks on named preview generations with synthetic
tests of current code; it is not a fresh end-to-end run on the latest pair. No
independent audit is being claimed, and live provider connectivity for the
current preview remains unverified.

Would you be open to a short technical review or a small pilot using disposable
accounts? We’d value feedback on the receiving-client contract, account setup
and provider handoff, user-visible outcomes, and the evidence you would need
before evaluating an integration. We can share the Connect contract and local
preview instructions for review.

**Maintainer feedback questions**

- What interface, lifecycle and failure details would your team need to assess the receiving-client contract?
- Which account types and provider handoffs should a pilot cover first?
- What compatibility, security review and user-experience evidence would you require before considering a client integration?

**Pilot invitation**

We’re seeking one or two email-client maintainers to review the local Mac
preview and, if useful, try a scoped pilot with disposable profiles and test
accounts. The pilot is for technical feedback; it does not imply endorsement,
partnership or official client support. Reply if you’re interested, and we can
coordinate a review build and test plan.
