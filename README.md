# f-tool

Finance tracking tool for budget watching.

## Repository layout

| Path | Description |
|------|-------------|
| [`backend/`](backend/) | Rust + Axum API (PostgreSQL, Docker Compose, SQLx migrations, health route) |

## Quick start

```bash
cd backend
cp .env.example .env   # optional
docker compose up -d
cargo run
```

See [backend/README.md](backend/README.md) for architecture and full setup.