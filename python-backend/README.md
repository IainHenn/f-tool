# python-backend

Flask API for Plaid Link, token exchange, transaction sync, and webhooks. Uses the PostgreSQL instance from `backend/docker-compose.yml`.

## Routes

| Method | Path | Purpose |
|--------|------|---------|
| `POST` | `/plaid/link-token` | Create a Link token (omit `item_id` for first connect; pass `item_id` for update/reconnect) |
| `POST` | `/plaid/exchange` | Exchange `public_token`, save encrypted `access_token` + `item_id`, then `sync_item` |
| `POST` | `/plaid/webhook` | Verify Plaid JWT; on `SYNC_UPDATES_AVAILABLE` call `sync_item` |
| `GET` | `/plaid/item` | Connection status from the database |
| `GET` | `/plaid/transactions` | Synced transactions from the database |
| `GET` | `/health` | App + database probe |

`sync_item` is shared by exchange and webhook: it pages `/transactions/sync`, then in one Postgres transaction upserts added/modified rows, deletes removed ids, and stores `next_cursor`.

## Setup

```bash
cd ../backend && docker compose up -d
cd ../python-backend
cp .env.example .env   # then fill PLAID_CLIENT_ID, PLAID_SECRET, PLAID_TOKEN_ENCRYPTION_KEY
python -m venv .venv
source .venv/Scripts/activate   # Git Bash on Windows
pip install -r requirements.txt
flask run --host 127.0.0.1 --port 5000
```

Generate an encryption key:

```bash
python -c "from cryptography.fernet import Fernet; print(Fernet.generate_key().decode())"
```

For live webhooks, expose this app with ngrok and set `PLAID_WEBHOOK_URL` to `https://<host>/plaid/webhook`.

Sandbox: First National Bank, user `user_good`, password `pass_good`. You only log in once unless Plaid returns `ITEM_LOGIN_REQUIRED` (password change, consent expiry). Then use Link in update mode via `POST /plaid/link-token` with `{ "item_id": "..." }` — do not create a new Item.
