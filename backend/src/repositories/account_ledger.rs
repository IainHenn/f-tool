use sqlx::{PgPool, PgTransaction};

use crate::models::{AccountLedgerModel, AccountLedgerEditModel};

#[derive(Clone)]
pub struct AccountLedgerRepository {
    pool: PgPool
}

impl AccountLedgerRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool}
    }

    // Dones
    pub async fn get_charges(&self) -> Result<Vec<AccountLedgerModel>, sqlx::Error> {
        sqlx::query_as::<_, AccountLedgerModel>(
            r#"
            SELECT
                al.id::text AS id,
                al.charge_title AS payment_title,
                al.charge_description AS payment_description,
                al.amount,
                al.date_created::text AS date_created,
                al.date_updated::text AS date_updated,
                ct.charge_type
            FROM account_ledger al
            JOIN charge_types ct ON ct.id = al.charge_type_id
            ORDER BY al.date_created DESC
            "#,
        )
        .fetch_all(&self.pool)
        .await
    }

    // Not done
    pub async fn edit_charge(&self) -> Result<Vec<AccountLedgerEditModel>, sqlx::Error> {
        sqlx::query_as::<_, AccountLedgerModel>(
            r#"
            SELECT
                al.id::text AS id,
                al.charge_title AS payment_title,
                al.charge_description AS payment_description,
                al.amount,
                al.date_created::text AS date_created,
                al.date_updated::text AS date_updated,
                ct.charge_type
            FROM account_ledger al
            JOIN charge_types ct ON ct.id = al.charge_type_id
            ORDER BY al.date_created DESC
            "#,
        )
        .fetch_all(&self.pool)
        .await
    }

    // Done
    pub async fn delete_charge(&self, id: &String) -> Result<String, sqlx::Error> {
        let mut tx: PgTransaction<'_> = self.pool.begin().await?;

        let deleted_id = sqlx::query_as::<_, AccountLedgerModel>(
            r#"
            DELETE FROM account_ledger WHERE id = $1 RETURNING id::text
            "#,
        )
        .bind(id)
        .fetch_one(&mut *tx)
        .await?
        .id;

        tx.commit().await?;

        return Ok(deleted_id);
    }

    // Done
    pub async fn get_charge(&self, id: &String) -> Result<Vec<AccountLedgerModel>, sqlx::Error> {
        sqlx::query_as::<_, AccountLedgerModel>(
            r#"
            SELECT
                al.id::text AS id,
                al.charge_title AS payment_title,
                al.charge_description AS payment_description,
                al.amount,
                al.date_created::text AS date_created,
                al.date_updated::text AS date_updated,
                ct.charge_type
            FROM account_ledger al
            JOIN charge_types ct ON ct.id = al.charge_type_id
            WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_all(&self.pool)
        .await
    }

    // Not done
    pub async fn batch_add_charge(&self, charges: &Vec<AccountLedgerModel>) -> Result<Vec<AccountLedgerModel>, sqlx::Error> {
        sqlx::query_as::<_, AccountLedgerModel>(
            r#"
            SELECT
                al.id::text AS id,
                al.charge_title AS payment_title,
                al.charge_description AS payment_description,
                al.amount,
                al.date_created::text AS date_created,
                al.date_updated::text AS date_updated,
                ct.charge_type
            FROM account_ledger al
            JOIN charge_types ct ON ct.id = al.charge_type_id
            ORDER BY al.date_created DESC
            "#,
        )
        .fetch_all(&self.pool)
        .await
    }

    // Not done
    pub async fn batch_edit_charge(&self, charges: &Vec<AccountLedgerEditModel>) -> Result<Vec<AccountLedgerModel>, sqlx::Error> {
        sqlx::query_as::<_, AccountLedgerModel>(
            r#"
            SELECT
                al.id::text AS id,
                al.charge_title AS payment_title,
                al.charge_description AS payment_description,
                al.amount,
                al.date_created::text AS date_created,
                al.date_updated::text AS date_updated,
                ct.charge_type
            FROM account_ledger al
            JOIN charge_types ct ON ct.id = al.charge_type_id
            ORDER BY al.date_created DESC
            "#,
        )
        .fetch_all(&self.pool)
        .await
    }

    // Done
    pub async fn batch_delete_charge(&self, ids: &String) -> Result<Vec<String>, sqlx::Error> {
        let mut tx: sqlx::Transaction<'_, sqlx::Postgres> = self.pool.begin().await?;

        let deleted_ids = sqlx::query_scalar::<_, String>(
            r#"
            DELETE FROM account_ledger
            WHERE id = ANY($1)
            RETURNING id::text
            "#,
        )
        .bind(ids)
        .fetch_all(&mut *tx)
        .await?;

        tx.commit().await?;

        return Ok(deleted_ids);
    }


}