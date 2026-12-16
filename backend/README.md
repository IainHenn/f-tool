# f-tool backend

Rust API for budget watching, built with **Axum**, **SQLx**, and **PostgreSQL**.

Run all commands below from this `backend/` directory.

## Architecture

| Layer | Location | Role |
|-------|----------|------|
| **Controller** | `src/controllers/` | HTTP handlers, status codes, JSON DTOs |
| **Service** | `src/services/` | Application / business rules (e.g. overall health from DB check) |
| **Repository** | `src/repositories/` | Database access (SQLx) |
| **Model** | `src/models/` | Domain types |
| **DB** | `src/db.rs`, `migrations/` | Connection pool and SQLx migrations |
| **State** | `src/state.rs` | Shared `AppState` wired into Axum |

Schema for `charge_types` and `account_ledger` is in `migrations/001_create_charge_types_and_account_ledger.sql`. Migrations run automatically on startup. Application code for those tables is left for you to add later.

## Health check

```text
GET /health
```

Returns JSON with overall `status` and per-check details (database connectivity). HTTP `200` when healthy, `503` when degraded.

Example:

```json
{"status":"ok","database":"ok"}
```

## Prerequisites

- Rust 1.76+ (2021 edition)
- [Docker](https://docs.docker.com/get-docker/) (recommended for PostgreSQL)

## Database (Docker Compose)

```bash
cp .env.example .env   # optional — defaults work without a .env file
docker compose up -d
```

Compose exposes Postgres on host port **5433** by default. It creates `f_tool_dev` and runs `docker/initdb` to add `f_tool_test`.

If the volume already has tables from a previous stack (Flyway, SQLx, Ecto), reset with `docker compose down -v` or align migrations manually.

Override `POSTGRES_*`, `HTTP_HOST`, `HTTP_PORT`, or set `DATABASE_URL` directly (see `.env.example`).

## Setup and run

With Postgres running:

```bash
cargo run
```

Health: [http://127.0.0.1:8080/health](http://127.0.0.1:8080/health).

## Test

```bash
cargo test
```