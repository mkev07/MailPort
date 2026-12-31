// Synthetic evaluation. The executable is the repository's Rust compatibility fixture.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { connectAccounts } from '@mailport/sdk';

const sender = process.argv[2];
if (!sender) throw new Error('Pass the absolute path to the compatibility fixture executable.');

const accounts = Array.from({ length: 5 }, (_, i) => {
  const email = `fixture-${i}@example.com`;
  const auth = i === 4 ? { type: 'oauth', providerId: 'google' }
    : { type: 'password', password: 'synthetic-only' };
  return {
    id: `00000000-0000-4000-8000-${String(i + 1).padStart(12, '0')}`,
    email, displayName: `Fixture ${i + 1}`,
    incoming: { host: 'imap.example.com', port: 993, security: 'tls', username: email, auth },
    outgoing: { host: 'smtp.example.com', port: 465, security: 'tls', username: email, auth },
  };
});

const saved = new Set();
const adapter = {
  async upsertAccount(account) {
    if (account.id === accounts[4].id) throw new Error('OAuth reached password storage');
    if (account.id === accounts[1].id) throw new Error('Synthetic conflict');
    if (account.id === accounts[2].id) return 'unknown';
    saved.add(account.id);
  },
};

async function run(receiptLost = false) {
  let reported;
  let closed = false;
  const result = await connectAccounts({
    clientName: 'Synthetic Connect Receiver',
    adapter,
    transport: {
      async availability() { return 'available'; },
      async request(requestFile) {
        const { package: serialized, packageCode: code } = JSON.parse(execFileSync(sender, ['seal-transfer'], {
          input: JSON.stringify({ requestFile, accounts, ids: accounts.map(account => account.id) }),
          encoding: 'utf8',
        }));
        return {
          status: 'package', serialized, code,
          async report(outcomes) {
            reported = outcomes;
            if (receiptLost) throw new Error('Synthetic receipt loss');
          },
        };
      },
      close() { closed = true; },
    },
  });
  assert.equal(closed, true);
  assert.equal(result.status, receiptLost ? 'receipt-unconfirmed' : 'reported');
  assert.deepEqual(result.accounts.map(account => account.status), ['saved', 'failed', 'unknown', 'saved', 'needs-sign-in']);
  assert.deepEqual(result.accounts[4].providerSignIn, { email: 'fixture-4@example.com', providerIds: ['google'] });
  assert.deepEqual(reported, ['saved', 'failed', 'unknown', 'saved', 'needs-sign-in']);
}
await run();
await run(true);
assert.equal(saved.size, 2);
console.log('Connect fixture passed: ordered results, duplicate retry and receipt loss.');
