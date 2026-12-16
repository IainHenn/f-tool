import { useCallback, useEffect, useState } from "react";
import PlaidConnect from "./PlaidConnect";
import {
  getItem,
  getTransactions,
  type PlaidItem,
  type PlaidTransaction,
} from "./api";
import "./App.css";

function formatAmount(amount: number, currency: string | null) {
  const absolute = Math.abs(amount);
  const formatted = new Intl.NumberFormat("en-US", {
    style: "currency",
    currency: currency || "USD",
  }).format(absolute);
  return amount > 0 ? `-${formatted}` : formatted;
}

export default function App() {
  const [item, setItem] = useState<PlaidItem | null>(null);
  const [transactions, setTransactions] = useState<PlaidTransaction[]>([]);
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
      setError(err instanceof Error ? err.message : "Failed to load Plaid data");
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
        <h1>Bank connection</h1>
        <p className="lede">
          Connect once through Plaid Link. After that, this app reads Kinecta (or Sandbox)
          activity from your database — not from Plaid on every page load.
        </p>
      </header>

      <section className="card">
        <h2>Status</h2>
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
          <p>Nothing stored yet. Connect a bank, then wait for the first sync.</p>
        ) : (
          <table>
            <thead>
              <tr>
                <th>Date</th>
                <th>Name</th>
                <th>Category</th>
                <th>Amount</th>
              </tr>
            </thead>
            <tbody>
              {transactions.map((tx) => (
                <tr key={tx.transaction_id}>
                  <td>{tx.date}</td>
                  <td>
                    {tx.merchant_name || tx.name}
                    {tx.pending ? <span className="pending"> pending</span> : null}
                  </td>
                  <td>{tx.personal_finance_category || "—"}</td>
                  <td className={tx.amount > 0 ? "debit" : "credit"}>
                    {formatAmount(tx.amount, tx.iso_currency_code)}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </section>
    </main>
  );
}
