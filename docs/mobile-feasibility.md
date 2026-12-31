# Mobile feasibility

This is a design decision for future platform work. The current preview
remains desktop-only.

## iOS

The sandbox gives MailPort and each email client separate containers.
Universal Links require an app entitlement and a matching association file
on a domain the publisher controls. Use a link only to route the user to
the correct app. A route by itself cannot authorize account transfer.

An iOS Vault could keep encrypted data in its own container and use
Keychain access controls with LocalAuthentication for optional quick unlock.
Keep passphrase recovery available after biometric changes and device
replacement. Avoid a shared Keychain group with independent email clients.
The first viable integration is an explicitly selected encrypted file handed
to a cooperating client through the document picker or share sheet. A
direct handoff needs a client that implements an import protocol and a
separate review of lifecycle and app identity.

**Decision:** Defer direct Connect on iOS. Revisit the file handoff when a
recipient commits to supporting it.

- [Associated Domains and Universal Links](https://developer.apple.com/documentation/xcode/supporting-associated-domains)
- [Biometric protection for Keychain items](https://developer.apple.com/documentation/localauthentication/accessing-keychain-items-with-face-id-or-touch-id)

## Android

Android isolates app data by UID. Verified App Links associate a domain
with a package and signing certificate using Digital Asset Links. Use links
for navigation and design separate checks for any direct transfer.
The Storage Access Framework can hand an explicitly selected encrypted
document to a client that implements import.

Keep private Vault storage app-scoped. Android Keystore and BiometricPrompt
can gate use of a local key, subject to device support and enrollment
behavior. Keep a passphrase fallback on devices where native quick unlock
is unavailable. Direct IPC would need validation of the live caller's
package and signing identity plus lifecycle tests. Export only the component
needed by the protocol and keep encrypted package contents out of links.

**Decision:** Defer direct Connect on Android. Start with a file-flow pilot
only after a recipient commits to supporting it.

- [Android application sandbox](https://source.android.com/docs/security/app-sandbox)
- [Verified App Links](https://developer.android.com/training/app-links/verify-applinks)
- [Android Keystore](https://developer.android.com/privacy-and-security/keystore)
- [Biometric authentication](https://developer.android.com/identity/sign-in/biometric-auth)
- [Storage Access Framework](https://developer.android.com/guide/topics/providers/document-provider)

## Provider and release constraints

In either OS, Google and Microsoft sign-in should run through the receiving
client's provider flow with that client's credentials and registered redirect.
Use the external user agent required by the provider for native OAuth.
A mobile Vault cannot configure an arbitrary mail client or move its
existing provider tokens between apps. Browser handoffs and biometric
availability need device testing before any support claim.

Verify app registration, consent requirements, and scopes with each provider
before committing to a pilot. App Links establish OS routing ownership.
The provider still determines which redirect types it accepts for an app.

- [Google OAuth for installed apps](https://developers.google.com/identity/protocols/oauth2/native-app)
- [Microsoft redirect URI restrictions](https://learn.microsoft.com/en-us/entra/identity-platform/reply-url)
