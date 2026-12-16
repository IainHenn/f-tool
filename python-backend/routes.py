from flask import Blueprint, jsonify, request
from plaid import PlaidError
from plaid.core.api_error import ApiError

from config import (
    PLAID_CLIENT_NAME,
    PLAID_CLIENT_USER_ID,
    PLAID_COUNTRY_CODES,
    PLAID_WEBHOOK_URL,
)
from plaid_client import plaid_client
from plaid_sync import (
    ItemLoginRequired,
    get_item,
    list_transactions,
    mark_login_required,
    save_item,
    serialize_item,
    sync_item,
)
from plaid_webhooks import verify_plaid_webhook
from token_crypto import decrypt_access_token

plaid_bp = Blueprint("plaid", __name__, url_prefix="/plaid")


def _plaid_error_response(error: ApiError):
    if isinstance(error.body, PlaidError):
        return (
            jsonify(
                error=error.body.error_code,
                error_type=error.body.error_type,
                message=error.body.error_message,
            ),
            error.status_code or 400,
        )
    return jsonify(error="PLAID_API_ERROR", message=str(error)), error.status_code or 500


@plaid_bp.post("/link-token")
def create_link_token():
    body = request.get_json(silent=True) or {}
    item_id = body.get("item_id")
    update_mode = bool(body.get("update") or item_id)

    kwargs = {
        "client_name": PLAID_CLIENT_NAME,
        "language": "en",
        "country_codes": PLAID_COUNTRY_CODES,
        "user": {"client_user_id": PLAID_CLIENT_USER_ID},
    }
    if PLAID_WEBHOOK_URL:
        kwargs["webhook"] = PLAID_WEBHOOK_URL

    if update_mode:
        item = get_item(item_id) if item_id else get_item()
        if item is None:
            return jsonify(error="ITEM_NOT_FOUND"), 404
        kwargs["access_token"] = decrypt_access_token(item["access_token_encrypted"])
    else:
        kwargs["products"] = ["transactions"]

    try:
        response = plaid_client().link.create_token(**kwargs)
    except RuntimeError as error:
        return jsonify(error="PLAID_NOT_CONFIGURED", message=str(error)), 503
    except ApiError as error:
        return _plaid_error_response(error)

    return jsonify(link_token=response.link_token, expiration=getattr(response, "expiration", None))


@plaid_bp.post("/exchange")
def exchange_public_token():
    body = request.get_json(silent=True) or {}

    if body.get("update"):
        item = get_item(body.get("item_id")) if body.get("item_id") else get_item()
        if item is None:
            return jsonify(error="ITEM_NOT_FOUND"), 404
        try:
            sync_result = sync_item(item["item_id"])
        except ItemLoginRequired:
            return jsonify(error="ITEM_LOGIN_REQUIRED", item_id=item["item_id"]), 409
        except ApiError as error:
            return _plaid_error_response(error)
        return jsonify(item=serialize_item(get_item(item["item_id"])), sync=sync_result)

    public_token = body.get("public_token")
    if not public_token:
        return jsonify(error="MISSING_PUBLIC_TOKEN"), 400

    try:
        exchanged = plaid_client().item.exchange_public_token(public_token=public_token)
    except RuntimeError as error:
        return jsonify(error="PLAID_NOT_CONFIGURED", message=str(error)), 503
    except ApiError as error:
        return _plaid_error_response(error)

    institution = body.get("institution") or {}
    save_item(
        item_id=exchanged.item_id,
        access_token=exchanged.access_token,
        institution_id=institution.get("institution_id"),
        institution_name=institution.get("name"),
    )

    try:
        sync_result = sync_item(exchanged.item_id, wait_for_data=True)
    except ItemLoginRequired:
        return jsonify(
            error="ITEM_LOGIN_REQUIRED",
            item_id=exchanged.item_id,
            item=serialize_item(get_item(exchanged.item_id)),
        ), 409
    except ApiError as error:
        return _plaid_error_response(error)

    return jsonify(
        item=serialize_item(get_item(exchanged.item_id)),
        sync=sync_result,
    )


@plaid_bp.post("/webhook")
def plaid_webhook():
    raw_body = request.get_data()
    try:
        verify_plaid_webhook(raw_body, request.headers.get("Plaid-Verification"))
    except PermissionError as error:
        return jsonify(error="INVALID_WEBHOOK", message=str(error)), 401
    except Exception:
        return jsonify(error="WEBHOOK_VERIFICATION_FAILED"), 401

    payload = request.get_json(silent=True) or {}
    webhook_type = payload.get("webhook_type")
    webhook_code = payload.get("webhook_code")
    item_id = payload.get("item_id")

    if webhook_type == "TRANSACTIONS" and webhook_code == "SYNC_UPDATES_AVAILABLE" and item_id:
        try:
            sync_item(item_id)
        except LookupError:
            return jsonify(received=True, skipped="unknown_item"), 200
        except ItemLoginRequired:
            return jsonify(received=True, login_required=True), 200
        except ApiError:
            return jsonify(received=True, sync_error=True), 200

    if webhook_type == "ITEM" and webhook_code == "ERROR" and item_id:
        error = payload.get("error") or {}
        if error.get("error_code") == "ITEM_LOGIN_REQUIRED":
            mark_login_required(item_id)

    return jsonify(received=True), 200


@plaid_bp.get("/item")
def current_item():
    return jsonify(item=serialize_item(get_item()))


@plaid_bp.get("/transactions")
def transactions():
    limit = min(int(request.args.get("limit", 100)), 500)
    return jsonify(transactions=list_transactions(limit=limit))
