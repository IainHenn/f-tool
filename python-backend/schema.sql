CREATE TABLE IF NOT EXISTS plaid_items (
    item_id TEXT PRIMARY KEY,
    access_token_encrypted TEXT NOT NULL,
    institution_id TEXT,
    institution_name TEXT,
    cursor TEXT,
    login_required BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

ALTER TABLE account_ledger
    ADD COLUMN IF NOT EXISTS plaid_transaction_id TEXT;

ALTER TABLE account_ledger
    ADD COLUMN IF NOT EXISTS plaid_payload JSONB;

CREATE UNIQUE INDEX IF NOT EXISTS account_ledger_plaid_transaction_id_key
    ON account_ledger (plaid_transaction_id);

INSERT INTO charge_types (charge_type)
SELECT 'Plaid'
WHERE NOT EXISTS (
    SELECT 1 FROM charge_types WHERE charge_type = 'Plaid'
);
