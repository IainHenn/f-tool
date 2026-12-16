CREATE TABLE charge_types (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    charge_type TEXT NOT NULL
);

CREATE TABLE account_ledger (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    charge_title TEXT NOT NULL,
    charge_description TEXT,
    amount DOUBLE PRECISION NOT NULL,
    date_created TIMESTAMP WITHOUT TIME ZONE NOT NULL,
    date_updated TIMESTAMP WITHOUT TIME ZONE NOT NULL,
    charge_type_id UUID NOT NULL REFERENCES charge_types (id) ON DELETE RESTRICT
);

CREATE INDEX account_ledger_charge_type_id_idx ON account_ledger (charge_type_id);