# f-tool

Finance tracking tool for budget watching.

## Repository layout

| Path | Description |
|------|-------------|
| [`backend/`](backend/) | Rust + Axum API (PostgreSQL, Docker Compose, SQLx migrations, ledger/charge types) |
| [`python-backend/`](python-backend/) | Flask API for Plaid Link, token exchange, transaction sync, and webhooks |
| [`frontend/`](frontend/) | Vite + React UI for Plaid Link and synced transactions |

## Quick start

```bash
cd backend
cp .env.example .env   # optional
docker compose up -d
cargo run
```

See [backend/README.md](backend/README.md) for architecture and full setup.

Plaid (Flask + frontend):

```bash
cd backend && docker compose up -d
cd ../python-backend   # fill PLAID_CLIENT_ID / PLAID_SECRET in .env
flask run --host 127.0.0.1 --port 5000
cd ../frontend && npm install && npm run dev
```