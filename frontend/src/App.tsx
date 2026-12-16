import { useCallback, useEffect, useState } from "react";
import PlaidConnect from "./PlaidConnect";
import {
  getItem,
  getTransactions,
  type LedgerTransaction,
  type PlaidItem,
} from "./api";
import "./App.css";

function formatAmount(amount: number) {
  const absolute = Math.abs(amount);
  const formatted = new Intl.NumberFormat("en-US", {
    style: "currency",
    currency: "USD",
  }).format(absolute);
  return amount > 0 ? `-${formatted}` : formatted;
}

function PlaidDetails({ tx }: { tx: LedgerTransaction }) {
  const payload = tx.plaid_payload ?? {};
  const rows: [string, unknown][] = [
    ["transaction_id", tx.plaid_transaction_id],
    ["name", payload.name],
    ["merchant_name", payload.merchant_name],
    ["account_id", payload.account_id],
    ["pending", payload.pending],
    ["payment_channel", payload.payment_channel],
    ["category", payload.personal_finance_category],
    ["iso_currency_code", payload.iso_currency_code],
    ["authorized_date", payload.authorized_date],
  ].filter(([, value]) => value !== undefined && value !== null) as [string, unknown][];

  return (
    <details className="plaid-details">
      <summary>Plaid data</summary>
      <dl>
        {rows.map(([key, value]) => (
          <div key={key}>
            <dt>{key}</dt>
            <dd>
              <code>{typeof value === "string" ? value : JSON.stringify(value)}</code>
            </dd>
          </div>
        ))}
      </dl>
    </details>
  );
}

export default function App() {
  const [item, setItem] = useState<PlaidItem | null>(null);
  const [transactions, setTransactions] = useState<LedgerTransaction[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(true);

  const refresh = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const [{ item: nextItem }, { transactions: nextTransactions }] = await Promise.all([
        getItem(),
        getTransactions(),
      ]);
      setItem(nextItem);
      setTransactions(nextTransactions);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to load ledger data");
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  return (
    <main className="page">
      <header>
        <p className="eyebrow">f-tool</p>
        <h1>Ledger</h1>
        <p className="lede">
          All charges from your database. Bank-synced rows include a Plaid data dropdown.
        </p>
      </header>

      <section className="card">
        <h2>Bank connection</h2>
        {loading ? <p>Loading…</p> : null}
        {!loading && !item ? <p>No bank connected yet.</p> : null}
        {item ? (
          <dl>
            <div>
              <dt>Institution</dt>
              <dd>{item.institution_name || "Connected"}</dd>
            </div>
            <div>
              <dt>Item</dt>
              <dd>
                <code>{item.item_id}</code>
              </dd>
            </div>
            <div>
              <dt>Sync cursor</dt>
              <dd>{item.has_cursor ? "Saved" : "Not yet"}</dd>
            </div>
            <div>
              <dt>Login</dt>
              <dd>{item.login_required ? "Reconnect required" : "OK"}</dd>
            </div>
          </dl>
        ) : null}

        <div className="actions">
          {!item ? (
            <PlaidConnect
              mode="connect"
              label="Connect bank"
              onComplete={refresh}
              onError={setError}
            />
          ) : null}
          {item?.login_required ? (
            <PlaidConnect
              mode="reconnect"
              itemId={item.item_id}
              label="Reconnect"
              onComplete={refresh}
              onError={setError}
            />
          ) : null}
          <button type="button" className="secondary" onClick={() => void refresh()}>
            Refresh from database
          </button>
        </div>
        {error ? <p className="error">{error}</p> : null}
      </section>

      <section className="card">
        <h2>Transactions</h2>
        {transactions.length === 0 ? (
          <p>Nothing stored yet.</p>
        ) : (
          <table>
            <thead>
              <tr>
                <th>Date</th>
                <th>Title</th>
                <th>Type</th>
                <th>Amount</th>
                <th>Source</th>
              </tr>
            </thead>
            <tbody>
              {transactions.map((tx) => (
                <tr key={tx.id}>
                  <td>{tx.date}</td>
                  <td>
                    <div>{tx.title}</div>
                    {tx.from_plaid ? <PlaidDetails tx={tx} /> : null}
                  </td>
                  <td>{tx.charge_type}</td>
                  <td className={tx.amount > 0 ? "debit" : "credit"}>
                    {formatAmount(tx.amount)}
                  </td>
                  <td>{tx.from_plaid ? "Plaid" : "Manual"}</td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </section>
    </main>
  );
}
