const API_URL = import.meta.env.VITE_API_URL ?? "http://127.0.0.1:5000";

async function request<T>(path: string, init?: RequestInit): Promise<T> {
  const response = await fetch(`${API_URL}${path}`, {
    ...init,
    headers: {
      "Content-Type": "application/json",
      ...(init?.headers ?? {}),
    },
  });
  const body = (await response.json().catch(() => ({}))) as T & {
    error?: string;
    message?: string;
  };
  if (!response.ok) {
    throw new Error(body.message || body.error || `Request failed (${response.status})`);
  }
  return body;
}

export type PlaidItem = {
  item_id: string;
  institution_id: string | null;
  institution_name: string | null;
  login_required: boolean;
  has_cursor: boolean;
  created_at: string;
  updated_at: string;
};

export type PlaidTransaction = {
  transaction_id: string;
  item_id: string;
  account_id: string;
  amount: number;
  iso_currency_code: string | null;
  date: string;
  authorized_date: string | null;
  name: string | null;
  merchant_name: string | null;
  pending: boolean;
  personal_finance_category: string | null;
  payment_channel: string | null;
};

export function getItem() {
  return request<{ item: PlaidItem | null }>("/plaid/item");
}

export function getTransactions() {
  return request<{ transactions: PlaidTransaction[] }>("/plaid/transactions");
}

export function createLinkToken(itemId?: string) {
  return request<{ link_token: string; expiration: string }>("/plaid/link-token", {
    method: "POST",
    body: JSON.stringify(itemId ? { item_id: itemId } : {}),
  });
}

export function exchangePublicToken(
  publicToken: string,
  institution?: { institution_id?: string; name?: string },
) {
  return request<{ item: PlaidItem }>("/plaid/exchange", {
    method: "POST",
    body: JSON.stringify({ public_token: publicToken, institution }),
  });
}

export function finishReconnect(itemId: string) {
  return request<{ item: PlaidItem }>("/plaid/exchange", {
    method: "POST",
    body: JSON.stringify({ update: true, item_id: itemId }),
  });
}
