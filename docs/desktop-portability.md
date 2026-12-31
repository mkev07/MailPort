# Windows and Linux integration decisions

Keep the encrypted file flow and master-passphrase unlock on both platforms.
The current verified Connect implementation is Mac-specific. These proposals
cover future implementation and acceptance.

## Windows

Start with x64 Windows and the existing per-user NSIS preview. A possible
Connect transport is a local named pipe with a restrictive security
descriptor. Bind the session to the verified process on the pipe. Before
approving release, validate the running recipient against an expected signer
and application identity. A pipe name, caller-provided name, or same-user
ACL alone does not establish that the receiver is the expected client.

DPAPI can protect local unlock material in the user's Windows context.
Investigate Windows Hello for interactive authorization and use a
hardware-backed key only where the device and API provide that guarantee.
Test standard users, Hello unavailable or unenrolled, revocation of quick
unlock, and device replacement. Retain the master passphrase in every case.

Acceptance requires a signed installer and disposable user, verification of
pipe and file ACLs, peer identity across signing updates, account import and
restart, and clock skew and interrupted-transfer recovery. File import
alone supplies no evidence for the proposed IPC path.

- [Named pipe security](https://learn.microsoft.com/en-us/windows/win32/ipc/named-pipe-security-and-access-rights)
- [Authenticode trust verification](https://learn.microsoft.com/en-us/windows/win32/seccrypto/using-winverifytrust-to-verify-the-signature-of-a-pe-file)
- [DPAPI data protection](https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata)
- [Windows Hello verification](https://learn.microsoft.com/en-us/windows/apps/develop/security/windows-hello)

## Linux

Start with the existing Debian package and AppImage on x64 Ubuntu GNOME for
acceptance. Test both launch paths on a real desktop, including normal FUSE
mount, native file dialogs and lock behavior. Keep the file flow available
when the desktop keyring is absent, locked, or declines access.

A Unix socket and kernel peer credentials can identify the connected user
and process. That does not on its own establish a trustworthy publisher or
stable app identity across a loose binary, a package and an AppImage. Keep
local Connect deferred until there is an enforceable identity for a specific
distribution and receiving client.

Evaluate Secret Service for optional local unlock material after defining
the desired user-presence policy on the supported desktop. Availability and
access prompts depend on the session's keyring implementation. Keep the
master passphrase available when the service or suitable authentication is
absent.

- [Unix domain sockets and peer credentials](https://man7.org/linux/man-pages/man7/unix.7.html)
- [Secret Service specification](https://specifications.freedesktop.org/secret-service/latest/)
- [AppImage FUSE documentation](https://docs.appimage.org/user-guide/troubleshooting/fuse.html)
