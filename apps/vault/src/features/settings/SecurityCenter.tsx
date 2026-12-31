import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { CacheSettings } from "./CacheSettings";

type TransferEntry = {
  id: string;
  timestamp: number;
  method: string;
  outcome: string;
  recipient: string | null;
  selected: number;
  saved: number | null;
};

const dateFormat = new Intl.DateTimeFormat(undefined, { dateStyle: "medium", timeStyle: "short" });

function describeOutcome(entry: TransferEntry) {
  switch (entry.outcome) {
    case "complete":
    case "completed":
    case "attention":
      return entry.saved === null ? "Result received" : `${entry.saved} of ${entry.selected} saved`;
    case "saved":
    case "exported":
      return `${entry.selected} ${entry.selected === 1 ? "account" : "accounts"} packaged`;
    case "cancelled":
      return "Cancelled";
    default:
      return "Import status unknown";
  }
}

export function SecurityCenter() {
  const [history, setHistory] = useState<TransferEntry[]>();
  const [error, setError] = useState("");
  const [clearing, setClearing] = useState(false);
  const [confirmClear, setConfirmClear] = useState(false);
  const historyVersion = useRef(0);
  const historyHeading = useRef<HTMLHeadingElement>(null);
  const clearButton = useRef<HTMLButtonElement>(null);
  const cancelButton = useRef<HTMLButtonElement>(null);
  const restoreHistoryFocus = useRef(false);

  useLayoutEffect(() => {
    if (!restoreHistoryFocus.current) return;
    restoreHistoryFocus.current = false;
    const target = confirmClear ? cancelButton.current : clearButton.current;
    (target ?? historyHeading.current)?.focus();
  }, [confirmClear]);

  function showClearConfirmation(show: boolean) {
    restoreHistoryFocus.current = true;
    setConfirmClear(show);
  }

  useEffect(() => {
    let current = true;
    function loadHistory() {
      const version = ++historyVersion.current;
      void invoke<TransferEntry[]>("vault_transfer_history").then(
        (entries) => {
          if (current && version === historyVersion.current) {
            setHistory(entries);
            setError("");
          }
        },
        () => {
          if (current && version === historyVersion.current) setError("Could not load transfer history.");
        },
      );
    }
    const subscription = listen("vault-transfer-history-changed", loadHistory);
    void subscription.then(() => { if (current) loadHistory(); }, () => { if (current) loadHistory(); });
    return () => {
      current = false;
      void subscription.then((unlisten) => unlisten(), () => {});
    };
  }, []);

  async function clearHistory() {
    setClearing(true);
    setError("");
    try {
      await invoke("vault_clear_transfer_history");
      historyVersion.current += 1;
      setHistory([]);
      showClearConfirmation(false);
    } catch {
      setError("Could not clear transfer history.");
    } finally {
      setClearing(false);
    }
  }

  return (
    <section className="detail-section security-center" aria-labelledby="security-center-heading">
      <h3 id="security-center-heading">Security Center</h3>

      <section className="detail-section" aria-labelledby="vault-protection-heading">
        <h4 id="vault-protection-heading">Vault protection</h4>
        <p>Your vault is encrypted on this device. An encrypted backup still needs your master passphrase.</p>
      </section>

      <CacheSettings />

      <section className="detail-section" aria-labelledby="transfer-history-heading">
        <h4 id="transfer-history-heading" tabIndex={-1} ref={historyHeading}>Transfer history</h4>
        <p>Transfer history keeps up to 100 summaries for 90 days in your encrypted vault. To stop future sign-ins with a shared password, change or revoke it with your email provider.</p>
        <div role="status">
          {history?.length === 0 && <p>No transfers recorded.</p>}
          {!history && !error && <p>Loading transfer history…</p>}
        </div>
        {!!history?.length && (
          <ul className="direct-outcomes" aria-label="Recent transfers">
            {history.map((entry) => (
              <li key={entry.id}>
                <span>{entry.recipient || (entry.method === "file" ? "Encrypted file" : "Direct transfer")} · {dateFormat.format(entry.timestamp * 1000)}</span>
                <strong>{describeOutcome(entry)}</strong>
              </li>
            ))}
          </ul>
        )}
        {!!history?.length && (confirmClear ? (
          <div className="detail-section">
            <p>Clear history from this vault? Older backups can still contain these entries.</p>
            <div className="security-center-actions">
              <button type="button" className="secondary" ref={cancelButton} disabled={clearing} onClick={() => showClearConfirmation(false)}>Cancel</button>
              <button type="button" className="secondary" disabled={clearing} onClick={() => void clearHistory()}>{clearing ? "Clearing…" : "Clear history"}</button>
            </div>
          </div>
        ) : (
          <button type="button" className="secondary" ref={clearButton} onClick={() => showClearConfirmation(true)}>Clear history</button>
        ))}
        {error && <p role="alert">{error}</p>}
      </section>
    </section>
  );
}
