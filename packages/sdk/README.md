# MailPort SDK

MailPort's Node.js reference SDK helps a receiving email client import selected
account settings from MailPort Vault. This is a developer preview for synthetic
data; the package is marked private and is not configured for npm publication. It requires Node.js
22 or later and is distributed as an ES module.

The `@mailport/sdk/browser` entry exports the transfer receiver as a bundled
ES module. Use it in secure browser or extension contexts with Web Crypto and
X25519 support. It shares the Node receiver's request, validation, import and
retry logic. The browser's `transferPackageCode` returns a promise. The Node
entry continues to return the code synchronously.

The SDK handles request creation, transfer-code calculation, package
decryption, validation, and per-account results. The receiving application is
responsible for showing the verification codes, obtaining the user's approval,
storing credentials securely, configuring accounts, and handling provider
sign-in and partial writes. An imported password can be retained by the client.

For local development, clone the [MailPort repository](https://github.com/mkev07/MailPort),
run `npm ci`, and run `npm run check --workspace @mailport/sdk`. The
[synthetic receiver example](https://github.com/mkev07/MailPort/blob/main/packages/sdk/examples/receive-transfer.ts)
demonstrates the file flow without persisting accounts. The
[transfer specification](https://github.com/mkev07/MailPort/blob/main/docs/transfer.md)
describes the wire format and retry behavior; the
[security model](https://github.com/mkev07/MailPort/blob/main/docs/security.md)
describes host obligations and release gates.

To try the SDK in a separate project, run `npm pack --workspace @mailport/sdk`
from the repository root after `npm ci`. Packing builds both entry points.
Install the resulting tarball in the receiving project's directory with
`npm install /path/to/mailport-sdk-0.1.0.tgz`.

The package has not received independent security review. The SDK does not
prove that a provider accepted credentials or that a receiving client stored
them durably. OAuth accounts must complete the receiving client's own sign-in.

## Evaluate the Connect client API

Connect is a portable receiver API for Node 22+ and the browser build.
A native integration supplies a one-use `ConnectTransport` that verifies the
OS peer, opens the review in Vault and binds the result to the same exchange.
The SDK handles the existing encrypted package, ordered results and cleanup.
The patched Mac preview supplies its native transport to this SDK for client-first imports.
Browser callers need a trusted native bridge for direct Connect. The existing
file workflow remains available without that bridge.

For a synthetic run, build the existing Rust fixture from the repository root
and install the packed SDK in an empty project:

```sh
cargo build --locked -p mailport-core --example compatibility
mailport_fixture="$PWD/target/debug/examples/compatibility"
mailport_trial=$(mktemp -d)
npm pack --workspace @mailport/sdk --pack-destination "$mailport_trial"
cd "$mailport_trial"
npm init -y
npm install ./mailport-sdk-0.1.0.tgz
node node_modules/@mailport/sdk/examples/connect-receiver.mjs "$mailport_fixture"
```

The example tests ordered save, failure, uncertainty and OAuth outcomes with
a disposable in-memory adapter. The Rust executable is a synthetic sender.
The example exercises package handling without attesting to a native peer or
connecting to a mailbox.

Production adapters resolve only after a durable save or reconciliation.
Return `unknown` when a write may have landed. Throw for a confirmed failure
with zero writes. OAuth accounts bypass password storage and require sign-in
in the client. A `receipt-unconfirmed` result still includes known local
outcomes. Reconcile those records before attempting another transfer.
Keep account metadata, passwords and raw transport messages out of telemetry.
See `docs/connect-contract.md` in the [MailPort source checkout](https://github.com/mkev07/MailPort)
used to pack this SDK for native peer, consent and expiry requirements.

### Support and troubleshooting

| Environment | Supported evaluation |
| --- | --- |
| Node 22+ | Connect receiver API with a host transport, plus file transfer and vault APIs |
| Modern browser with Web Crypto | Receiver and file transfer API using `@mailport/sdk/browser` |
| Paired Mac Mailspring preview | Existing native Connect flow through the patched client |
| Windows and Linux | File transfer evaluation. Native Connect requires a separately reviewed platform integration. |

Install the repository dependencies with `npm ci` before packing, and
install the Rust toolchain before building the test sender. If Cargo uses a
custom target directory, pass the actual compatibility executable path to
the example. If a native transport reports unavailable or untrusted, check the
installed pair and its signing requirements. Use the file flow if you choose
manual pairing. An unconfirmed receipt calls for checking local account
records before attempting another save.

This private evaluation package uses `0.1.x` for pre-release development.
The Connect adapter surface may change before a supported release. Record
the source revision, lockfile, toolchain versions and tarball integrity with
any candidate. Keep the package private until publication is explicitly
approved and the supported client integration has passed the acceptance
matrix. Bundled component notices ship in the tarball.
