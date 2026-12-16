from cryptography.fernet import Fernet, InvalidToken

from config import PLAID_TOKEN_ENCRYPTION_KEY


def _fernet() -> Fernet:
    if not PLAID_TOKEN_ENCRYPTION_KEY:
        raise RuntimeError("PLAID_TOKEN_ENCRYPTION_KEY is not set")
    return Fernet(PLAID_TOKEN_ENCRYPTION_KEY.encode("utf-8"))


def encrypt_access_token(token: str) -> str:
    return _fernet().encrypt(token.encode("utf-8")).decode("utf-8")


def decrypt_access_token(token: str) -> str:
    try:
        return _fernet().decrypt(token.encode("utf-8")).decode("utf-8")
    except InvalidToken as exc:
        raise RuntimeError("Failed to decrypt stored Plaid access token") from exc
