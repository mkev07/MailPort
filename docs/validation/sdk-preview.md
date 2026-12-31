# SDK private evaluation

The clean-room walkthrough followed the SDK README in a disposable project.
It built the Rust synthetic sender, packed the SDK, installed the tarball and
ran the receiver. npm warned about blocked dependency install scripts, but the
documented workflow completed.

The reviewed tarball includes both ESM entry points and declarations, the
synthetic receiver and MIT notices for bundled components. A fresh tarball
built after the documentation fix passed a NodeNext consumer type-check and
the receiver example. The SDK suite passed 20 tests. Cross-language and
browser transfer compatibility checks passed.

The local tarball was built with Node 22.22.3, npm 12.0.1 and Rust 1.93.0
from uncommitted SDK changes based on `42cfc52`. The tarball SHA-256 was
`62b3ac2b06507085f6db8f2c4b28c677bdd2145baa93bc47c3778b0e7d272acc`.
The lockfile SHA-256 was
`747c5b21e237b34054d89416117a76094edd95f1adb391774fc82cb19a122a83`.
This identifies the local evaluation artifact. Release provenance needs a
clean committed source revision.

The patched Mailspring preview now uses the SDK for the client-first receiver
flow, while its existing native transport verifies the live Vault peer.
Release approval requires verifying a client using this SDK and completing
the signed Mac acceptance recorded under Milestone 4. The SDK remains private.


The SDK-backed Mailspring renderer passed a synthetic native-bridge test
using the Rust sender and real local credential storage. The returned receipt
listed one saved password account and one provider sign-in in package order.
Legacy verified, encrypted file and provider sign-in cases also passed.
On 31 December 2026, the owner tested the signed macOS preview pair.
Mailspring reported saving one test account. Vault displayed Import complete
and marked the account Saved, confirming the receipt reached Vault. The
apps reported that mail server connections had not been checked.

The 06D package recheck installed a fresh private `0.1.0` tarball in a
disposable consumer. The packed file list included both entry points and
declarations, the receiver example, the MIT license and the third-party
notices. A strict NodeNext consumer compiled against both entry points, and
the installed receiver passed ordered-result, duplicate-retry and receipt-loss
checks. The tarball SHA-256 was
`810921f35619005737dd65930014fca419397639b396fce34b0d82844dcfee1d`.
The same tarball SHA-256 was reproduced from a clean Git export of local SDK
snapshot `906ab36276aa2059d1a5c73e56b291af5a1e34b9` using the toolchain and
lockfile recorded above. The SDK suite, clean consumer install, declarations,
and receiver example passed again. The package still declares `private: true`.
This is local evaluation evidence. The independent Milestone 4 walkthrough
and authorization for any public release are still open.

The local macOS Mailspring matrix passed all ten scenarios against the pinned
upstream checkout: verified transport, Connect SDK, file import, provider
sign-in, write failure, crash before and after the write, orphan recovery,
credential conflict, and concurrent credential changes. Rust core, Vault
session, and cross-language compatibility checks also passed. These were
automated runs with disposable data. They do not replace the first-time
tester walkthrough required by 04G.

After all hosted checks passed on `376f897`, a clean Git export reproduced
the hosted SDK tarball digest `810921f35619005737dd65930014fca419397639b396fce34b0d82844dcfee1d`.
All 20 SDK tests passed. A disposable consumer installed that tarball and ran
the packaged receiver against the same revision's Rust fixture. Ordered
results, duplicate retry, and receipt-loss handling passed.
