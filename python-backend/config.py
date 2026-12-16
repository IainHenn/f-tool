import os

from dotenv import load_dotenv

load_dotenv()


def _env(key: str, default: str | None = None) -> str | None:
    value = os.getenv(key, default)
    return value if value not in ("", None) else default


def database_url() -> str:
    url = os.getenv("DATABASE_URL")
    if url:
        return url
    user = os.getenv("POSTGRES_USER", "postgres")
    password = os.getenv("POSTGRES_PASSWORD", "postgres")
    host = os.getenv("POSTGRES_HOST", "localhost")
    port = os.getenv("POSTGRES_PORT", "5433")
    database = os.getenv("POSTGRES_DB", "f_tool_dev")
    return f"postgresql://{user}:{password}@{host}:{port}/{database}"


DATABASE_URL = database_url()
CORS_ORIGINS = [
    origin.strip()
    for origin in os.getenv("CORS_ORIGINS", "http://localhost:5173,http://127.0.0.1:5173").split(",")
    if origin.strip()
]

PLAID_CLIENT_ID = os.getenv("PLAID_CLIENT_ID", "")
PLAID_SECRET = os.getenv("PLAID_SECRET", "")
PLAID_ENV = os.getenv("PLAID_ENV", "sandbox").lower()
PLAID_CLIENT_NAME = os.getenv("PLAID_CLIENT_NAME", "f-tool")
PLAID_CLIENT_USER_ID = os.getenv("PLAID_CLIENT_USER_ID", "f-tool-owner")
PLAID_COUNTRY_CODES = [
    code.strip()
    for code in os.getenv("PLAID_COUNTRY_CODES", "US").split(",")
    if code.strip()
]
PLAID_WEBHOOK_URL = _env("PLAID_WEBHOOK_URL")
PLAID_SKIP_WEBHOOK_VERIFICATION = os.getenv(
    "PLAID_SKIP_WEBHOOK_VERIFICATION", "false"
).lower() in ("1", "true", "yes")
PLAID_TOKEN_ENCRYPTION_KEY = os.getenv("PLAID_TOKEN_ENCRYPTION_KEY", "")
