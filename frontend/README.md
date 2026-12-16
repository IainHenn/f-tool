# frontend

Vite + React UI for connecting a bank with Plaid Link and reading synced transactions from the Flask API.

```bash
cd frontend
npm install
npm run dev
```

Requires `python-backend` on `http://127.0.0.1:5000` (see `VITE_API_URL`).

- **Connect bank** → `POST /plaid/link-token` → Plaid Link → `POST /plaid/exchange`
- **Reconnect** (only if `login_required`) → Link update mode. Same Item, no new `access_token` exchange.
