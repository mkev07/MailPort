# Credential broker decision

Keep one-time account transfer and client-owned OAuth for the current release.
Defer a broker prototype until an email-client maintainer identifies a
supported integration point and agrees to test it. The Mailspring adapter
and Thunderbird Experiment currently configure client-owned accounts.
Neither integration exposes a supported way for MailPort to supply mail
sessions without also provisioning credentials.

| Option | What the client receives | Availability and revocation |
| --- | --- | --- |
| Client-owned provider OAuth | MailPort sends setup metadata. The provider issues tokens directly to the client after sign-in. Scope depends on the provider and protocol. Google IMAP and SMTP can require full mail scope. Microsoft offers separate delegated IMAP and SMTP permissions. | MailPort can close after setup. Provider revocation controls future token use according to provider behavior. The client can retain already downloaded mail. |
| Local connection broker | A cooperating client would receive access to mail operations over an authenticated local connection. Reusable credentials and provider tokens would stay with the broker. Scope must be enforced per account and operation by the broker. | The broker must run for new operations, and remote mail still needs a network connection. Revocation can stop new broker operations and close active broker sessions. Previously downloaded mail remains in the client. |

A broker would need a separate lifecycle and trust review on every supported
OS. Define what happens when Vault locks, the broker exits, or the machine
sleeps. Verify peer identity using supported platform facilities before
allowing any account operation. Restrict any first prototype to a disposable
mail fixture and test denial of future access after revocation. An existing
one-time share remains governed by credential rotation or provider revocation.

Provider references: [Google IMAP and SMTP OAuth](https://developers.google.com/workspace/gmail/imap/xoauth2-protocol)
and [Microsoft IMAP and SMTP OAuth](https://learn.microsoft.com/en-us/exchange/client-developer/legacy-protocols/how-to-authenticate-an-imap-pop-smtp-application-by-using-oauth).
