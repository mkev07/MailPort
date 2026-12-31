import assert from 'node:assert/strict';
import test from 'node:test';
import { connectAccounts, type ConnectTransport } from '../src/index.js';

const adapter = {
  async upsertAccount() { assert.fail('Unexpected account write'); },
};

test('untrusted availability stops before requesting a transfer', async () => {
  let closed = false;
  const transport: ConnectTransport = {
    async availability() { return 'untrusted'; },
    async request() { assert.fail('Unexpected request'); },
    close() { closed = true; },
  };
  assert.deepEqual(await connectAccounts({ clientName: 'Synthetic client', transport, adapter }), {
    status: 'unavailable',
  });
  assert.equal(closed, true);
});

test('confirmed cancellation and an interrupted request have different results', async () => {
  const transport: ConnectTransport = {
    async availability() { return 'available'; },
    async request() { return { status: 'cancelled' }; },
    close() {},
  };
  const options = { clientName: 'Synthetic client', transport, adapter };
  assert.deepEqual(await connectAccounts(options), { status: 'cancelled' });
  transport.request = async () => { throw new Error('synthetic private detail'); };
  assert.deepEqual(await connectAccounts(options), { status: 'unknown' });
});

test('an already-aborted request closes without probing the transport', async () => {
  let closed = false;
  const transport: ConnectTransport = {
    async availability() { assert.fail('Unexpected probe'); },
    async request() { assert.fail('Unexpected request'); },
    close() { closed = true; },
  };
  assert.deepEqual(await connectAccounts({
    clientName: 'Synthetic client', transport, adapter, signal: AbortSignal.abort(),
  }), { status: 'cancelled' });
  assert.equal(closed, true);
});
