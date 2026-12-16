from plaid import Plaid, PlaidEnvironment

from config import PLAID_CLIENT_ID, PLAID_ENV, PLAID_SECRET

_ENVIRONMENTS = {
    "sandbox": PlaidEnvironment.SANDBOX,
    "production": PlaidEnvironment.PRODUCTION,
}


def plaid_client() -> Plaid:
    if PLAID_ENV not in _ENVIRONMENTS:
        raise RuntimeError(f"Unknown PLAID_ENV {PLAID_ENV!r}; use sandbox or production")
    if not PLAID_CLIENT_ID or not PLAID_SECRET:
        raise RuntimeError("PLAID_CLIENT_ID and PLAID_SECRET must be set")
    return Plaid(
        environment=_ENVIRONMENTS[PLAID_ENV],
        client_id=PLAID_CLIENT_ID,
        secret=PLAID_SECRET,
        version="2020-09-14",
    )
