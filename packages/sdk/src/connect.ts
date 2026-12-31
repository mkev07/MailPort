import { ImportRequestSession } from './transfer-session.js';
import type { Account } from './schema.js';

export type ConnectAvailability = 'available' | 'unavailable' | 'unsupported' | 'untrusted';

export interface ConnectAccountResult {
  accountId: string;
  status: 'saved' | 'needs-sign-in' | 'failed' | 'unknown';
  /** Keep in the local UI. Receipt reports carry status values only. */
  providerSignIn?: { email: string; providerIds: readonly string[] };
}

export interface ConnectAdapter {
  /** Return after a durable save or reconciliation. Throw only if no write
   * landed. Return unknown if durable state cannot be established. OAuth
   * accounts are deferred by the SDK and never reach this method. */
  upsertAccount(account: Account): Promise<void | 'unknown'>;
}

export type ConnectExchange =
  | { status: 'unavailable' | 'cancelled' }
  | {
      status: 'package';
      serialized: string;
      code: string;
      /** Send the outcomes for this exchange, in package order. */
      report(outcomes: readonly ConnectAccountResult['status'][]): Promise<void>;
    };

/** Implement in the native host. The host verifies the OS peer in both
 * directions and binds the exchange and report to the same live session.
 * The SDK cannot authenticate a channel supplied by the host. */
export interface ConnectTransport {
  availability(): Promise<ConnectAvailability>;
  /** Cancellation before delivery closes the pending request. Resolve with
   * cancelled only if the host knows no package was delivered. */
  request(requestFile: string, signal?: AbortSignal): Promise<ConnectExchange>;
  close(): void;
}

export type ConnectResult =
  | { status: 'unavailable' | 'cancelled' | 'unknown' }
  | { status: 'reported' | 'receipt-unconfirmed'; accounts: readonly ConnectAccountResult[] };

/** Run one approved transfer. For a retry, create a fresh request and
 * reconcile existing records in the adapter before writing. */
export async function connectAccounts(options: {
  clientName: string;
  transport: ConnectTransport;
  adapter: ConnectAdapter;
  signal?: AbortSignal;
}): Promise<ConnectResult> {
  const { clientName, transport, adapter, signal } = options;
  let session: ImportRequestSession | undefined;
  try {
    if (signal?.aborted) return { status: 'cancelled' };
    if (await transport.availability() !== 'available') return { status: 'unavailable' };
    if (signal?.aborted) return { status: 'cancelled' };
    session = await ImportRequestSession.create(clientName);
    if (signal?.aborted) return { status: 'cancelled' };
    const exchange = await transport.request(session.requestFile, signal);
    if (exchange.status !== 'package') return { status: exchange.status };
    // A package can arrive just as cancellation is requested. Preserve
    // any known writes and let the adapter finish its current operation.
    const uncertain = new Set<string>();
    const providers = new Map<string, NonNullable<ConnectAccountResult["providerSignIn"]>>();
    const { results } = await session.importPackage({
      serialized: exchange.serialized,
      verifiedCode: exchange.code,
      adapter: {
        async upsertAccount(account) {
          const oauth = [account.incoming.auth, account.outgoing.auth]
            .filter(auth => auth.type === 'oauth');
          if (oauth.length) {
            providers.set(account.id, {
              email: account.email,
              providerIds: [...new Set(oauth.map(auth => auth.providerId))],
            });
            return;
          }
          const id = account.id;
          if (await adapter.upsertAccount(account) === 'unknown') {
            uncertain.add(id);
            throw new Error('Unconfirmed local write');
          }
        },
      },
      ...(signal ? { signal } : {}),
    });
    const accounts = results.map(({ accountId, status }): ConnectAccountResult => {
      const providerSignIn = providers.get(accountId);
      return {
        accountId,
        status: uncertain.has(accountId) ? 'unknown'
          : status === 'configured' ? 'saved' : status === 'needs-sign-in' ? 'needs-sign-in' : 'failed',
        ...(providerSignIn && status === 'needs-sign-in' ? { providerSignIn } : {}),
      };
    });
    try {
      await exchange.report(accounts.map(({ status }) => status));
      return { status: 'reported', accounts };
    } catch {
      return { status: 'receipt-unconfirmed', accounts };
    }
  } catch {
    return { status: 'unknown' };
  } finally {
    session?.close();
    try {
      transport.close();
    } catch {
      // Preserve the known result when cleanup fails.
    }
  }
}
