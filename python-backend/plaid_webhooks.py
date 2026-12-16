from __future__ import annotations

import hashlib
import hmac
import time

import jwt
from jwt import PyJWK

from config import PLAID_SKIP_WEBHOOK_VERIFICATION
from plaid_client import plaid_client

_key_cache: dict[str, dict] = {}


def _jwk_dict(key) -> dict:
    if hasattr(key, "dict"):
        return key.dict()
    if hasattr(key, "model_dump"):
        return key.model_dump()
    if isinstance(key, dict):
        return key
    raise ValueError("Unexpected webhook verification key shape")


def _verification_key(kid: str) -> dict:
    cached = _key_cache.get(kid)
    if cached:
        return cached
    response = plaid_client().webhook.get_verification_key(key_id=kid)
    key = _jwk_dict(response.key)
    if key.get("expired_at"):
        raise ValueError("Plaid webhook verification key is expired")
    _key_cache[kid] = key
    return key


def verify_plaid_webhook(raw_body: bytes, verification_header: str | None) -> None:
    if PLAID_SKIP_WEBHOOK_VERIFICATION:
        return
    if not verification_header:
        raise PermissionError("Missing Plaid-Verification header")

    header = jwt.get_unverified_header(verification_header)
    if header.get("alg") != "ES256":
        raise PermissionError("Unexpected Plaid webhook signing algorithm")
    kid = header.get("kid")
    if not kid:
        raise PermissionError("Plaid webhook JWT is missing kid")

    jwk = PyJWK.from_dict(_verification_key(kid))
    payload = jwt.decode(
        verification_header,
        jwk.key,
        algorithms=["ES256"],
        options={"require": ["iat", "request_body_sha256"]},
    )
    issued_at = int(payload["iat"])
    if abs(time.time() - issued_at) > 5 * 60:
        raise PermissionError("Plaid webhook JWT is too old")

    body_hash = hashlib.sha256(raw_body).hexdigest()
    claimed = payload["request_body_sha256"]
    if not hmac.compare_digest(body_hash, claimed):
        raise PermissionError("Plaid webhook body hash mismatch")
