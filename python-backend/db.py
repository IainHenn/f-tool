from pathlib import Path

import psycopg
from psycopg.rows import dict_row

from config import DATABASE_URL

SCHEMA_PATH = Path(__file__).with_name("schema.sql")


def connect():
    return psycopg.connect(DATABASE_URL, row_factory=dict_row)


def ensure_schema() -> None:
    sql = SCHEMA_PATH.read_text(encoding="utf-8")
    statements = [part.strip() for part in sql.split(";") if part.strip()]
    with connect() as conn:
        for statement in statements:
            conn.execute(statement)
        conn.commit()
