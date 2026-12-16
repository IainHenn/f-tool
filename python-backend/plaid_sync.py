from __future__ import annotations

import json
import time
from datetime import date, datetime
from typing import Any

from plaid import PlaidError
from plaid.core.api_error import ApiError
from psycopg.types.json import Json

from db import connect
from plaid_client import plaid_client
from token_crypto import decrypt_access_token, encrypt_access_token

PLAID_CHARGE_TYPE = "Plaid"

UPSERT_LEDGER_SQL = """
INSERT INTO account_ledger (
    charge_title,
    charge_description,
    amount,
    charge_type_id,
    date_created,
    date_updated,
    plaid_transaction_id,
    plaid_payload
) VALUES (
    %(charge_title)s,
    %(charge_description)s,
    %(amount)s,
    %(charge_type_id)s,
    %(date_created)s,
    now(),
    %(plaid_transaction_id)s,
    %(plaid_payload)s
)
ON CONFLICT (plaid_transaction_id) DO UPDATE SET
    charge_title = EXCLUDED.charge_title,
    charge_description = EXCLUDED.charge_description,
    amount = EXCLUDED.amount,
    plaid_payload = EXCLUDED.plaid_payload,
    date_updated = now()
"""


class ItemLoginRequired(Exception):
    def __init__(self, item_id: str):
        super().__init__("ITEM_LOGIN_REQUIRED")
        self.item_id = item_id


def _error_code(error: ApiError) -> str | None:
    if isinstance(error.body, PlaidError):
        return error.body.error_code
    return None


def _attr(obj: Any, name: str, default=None):
    if obj is None:
        return default
    if isinstance(obj, dict):
        return obj.get(name, default)
    return getattr(obj, name, default)


def _charge_label(tx: Any) -> str:
    merchant_name = _attr(tx, "merchant_name") or ""
    name = _attr(tx, "name") or ""
    return f"{merchant_name}: {name}"


def _ledger_date(tx: Any) -> datetime:
    raw = _attr(tx, "datetime") or _attr(tx, "date") or datetime.utcnow()
    if isinstance(raw, datetime):
        return raw.replace(tzinfo=None)
    if isinstance(raw, date):
        return datetime.combine(raw, datetime.min.time())
    if isinstance(raw, str):
        try:
            return datetime.fromisoformat(raw.replace("Z", "+00:00")).replace(tzinfo=None)
        except ValueError:
            return datetime.utcnow()
    return datetime.utcnow()


def _jsonable(value: Any) -> Any:
    if hasattr(value, "dict"):
        value = value.dict()
    elif hasattr(value, "model_dump"):
        value = value.model_dump()
    return json.loads(json.dumps(value, default=str))


def _ledger_row(tx: Any, charge_type_id: str) -> dict[str, Any]:
    label = _charge_label(tx)
    return {
        "charge_title": label,
        "charge_description": label,
        "amount": float(_attr(tx, "amount") or 0),
        "charge_type_id": charge_type_id,
        "date_created": _ledger_date(tx),
        "plaid_transaction_id": _attr(tx, "transaction_id"),
        "plaid_payload": Json(_jsonable(tx)),
    }


def _plaid_charge_type_id(conn) -> str:
    row = conn.execute(
        "SELECT id::text AS id FROM charge_types WHERE charge_type = %s LIMIT 1",
        (PLAID_CHARGE_TYPE,),
    ).fetchone()
    if row:
        return row["id"]
    created = conn.execute(
        "INSERT INTO charge_types (charge_type) VALUES (%s) RETURNING id::text AS id",
        (PLAID_CHARGE_TYPE,),
    ).fetchone()
    return created["id"]


def mark_login_required(item_id: str) -> None:
    with connect() as conn:
        conn.execute(
            """
            UPDATE plaid_items
            SET login_required = TRUE, updated_at = now()
            WHERE item_id = %s
            """,
            (item_id,),
        )
        conn.commit()


def save_item(
    item_id: str,
    access_token: str,
    institution_id: str | None = None,
    institution_name: str | None = None,
) -> None:
    encrypted = encrypt_access_token(access_token)
    with connect() as conn:
        conn.execute(
            """
            INSERT INTO plaid_items (
                item_id, access_token_encrypted, institution_id, institution_name, login_required
            ) VALUES (%s, %s, %s, %s, FALSE)
            ON CONFLICT (item_id) DO UPDATE SET
                access_token_encrypted = EXCLUDED.access_token_encrypted,
                institution_id = COALESCE(EXCLUDED.institution_id, plaid_items.institution_id),
                institution_name = COALESCE(EXCLUDED.institution_name, plaid_items.institution_name),
                login_required = FALSE,
                updated_at = now()
            """,
            (item_id, encrypted, institution_id, institution_name),
        )
        conn.commit()


def get_item(item_id: str | None = None) -> dict[str, Any] | None:
    with connect() as conn:
        if item_id:
            row = conn.execute(
                "SELECT * FROM plaid_items WHERE item_id = %s",
                (item_id,),
            ).fetchone()
        else:
            row = conn.execute(
                "SELECT * FROM plaid_items ORDER BY created_at DESC LIMIT 1"
            ).fetchone()
    return dict(row) if row else None


def list_transactions(limit: int = 100) -> list[dict[str, Any]]:
    with connect() as conn:
        rows = conn.execute(
            """
            SELECT
                al.id::text AS id,
                al.charge_title AS title,
                al.charge_description AS description,
                al.amount,
                al.date_created AS date_created,
                al.date_updated AS date_updated,
                ct.charge_type,
                al.plaid_transaction_id,
                al.plaid_payload
            FROM account_ledger al
            JOIN charge_types ct ON ct.id = al.charge_type_id
            ORDER BY al.date_created DESC
            LIMIT %s
            """,
            (limit,),
        ).fetchall()
    out = []
    for row in rows:
        item = dict(row)
        created = item.get("date_created")
        updated = item.get("date_updated")
        if isinstance(created, datetime):
            item["date"] = created.date().isoformat()
            item["date_created"] = created.isoformat()
        elif isinstance(created, date):
            item["date"] = created.isoformat()
            item["date_created"] = created.isoformat()
        else:
            item["date"] = created
        if isinstance(updated, datetime):
            item["date_updated"] = updated.isoformat()
        item["from_plaid"] = bool(item.get("plaid_transaction_id"))
        out.append(item)
    return out


def _apply_updates(
    item_id: str,
    added: list[Any],
    modified: list[Any],
    removed: list[Any],
    cursor: str | None,
) -> None:
    removed_ids = [rid for rid in (_attr(tx, "transaction_id") for tx in removed) if rid]
    with connect() as conn:
        with conn.transaction():
            charge_type_id = _plaid_charge_type_id(conn)
            for tx in added + modified:
                row = _ledger_row(tx, charge_type_id)
                if not row["plaid_transaction_id"]:
                    continue
                conn.execute(UPSERT_LEDGER_SQL, row)
            if removed_ids:
                conn.execute(
                    "DELETE FROM account_ledger WHERE plaid_transaction_id = ANY(%s)",
                    (removed_ids,),
                )
            conn.execute(
                """
                UPDATE plaid_items
                SET cursor = %s, login_required = FALSE, updated_at = now()
                WHERE item_id = %s
                """,
                (cursor or None, item_id),
            )


def _fetch_pages(access_token: str, start_cursor: str | None) -> tuple[list[Any], list[Any], list[Any], str | None]:
    client = plaid_client()
    cursor = start_cursor
    added: list[Any] = []
    modified: list[Any] = []
    removed: list[Any] = []

    while True:
        kwargs: dict[str, Any] = {"access_token": access_token, "count": 500}
        if cursor:
            kwargs["cursor"] = cursor
        page = client.transactions.sync(**kwargs)
        added.extend(page.added or [])
        modified.extend(page.modified or [])
        removed.extend(page.removed or [])
        next_cursor = page.next_cursor or None
        cursor = next_cursor
        if not page.has_more:
            return added, modified, removed, next_cursor


def sync_item(item_id: str, wait_for_data: bool = False) -> dict[str, Any]:
    item = get_item(item_id)
    if item is None:
        raise LookupError(f"Unknown Plaid item_id {item_id}")

    access_token = decrypt_access_token(item["access_token_encrypted"])
    start_cursor = item.get("cursor") or None
    attempts = 8 if wait_for_data else 3
    last_result: dict[str, Any] | None = None

    for attempt in range(attempts):
        try:
            added, modified, removed, next_cursor = _fetch_pages(access_token, start_cursor)
        except ApiError as error:
            code = _error_code(error)
            if code == "ITEM_LOGIN_REQUIRED":
                mark_login_required(item_id)
                raise ItemLoginRequired(item_id) from error
            if code == "TRANSACTIONS_SYNC_MUTATION_DURING_PAGINATION":
                continue
            raise

        if wait_for_data and not next_cursor and not (added or modified or removed):
            time.sleep(2)
            continue

        _apply_updates(item_id, added, modified, removed, next_cursor)
        last_result = {
            "item_id": item_id,
            "added": len(added),
            "modified": len(modified),
            "removed": len(removed),
            "cursor": next_cursor,
        }
        if next_cursor or not wait_for_data:
            return last_result

    return last_result or {
        "item_id": item_id,
        "added": 0,
        "modified": 0,
        "removed": 0,
        "cursor": start_cursor,
    }


def serialize_item(row: dict[str, Any] | None) -> dict[str, Any] | None:
    if row is None:
        return None
    created = row.get("created_at")
    updated = row.get("updated_at")
    return {
        "item_id": row["item_id"],
        "institution_id": row.get("institution_id"),
        "institution_name": row.get("institution_name"),
        "login_required": bool(row.get("login_required")),
        "has_cursor": bool(row.get("cursor")),
        "created_at": created.isoformat() if isinstance(created, datetime) else created,
        "updated_at": updated.isoformat() if isinstance(updated, datetime) else updated,
    }
