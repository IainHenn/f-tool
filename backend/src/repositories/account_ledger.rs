use sqlx::{PgPool, PgTransaction, Postgres, QueryBuilder};

use crate::models::{
    AccountLedgerEditModal, AccountLedgerEditModel, AccountLedgerModel, AddAccountLedgerModel,
};

#[derive(Clone)]
pub struct AccountLedgerRepository {
    pool: PgPool
}

impl AccountLedgerRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool}
    }

    // Done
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

    // Done
    pub async fn edit_charge(
        &self,
        edited_charge: &AccountLedgerEditModal,
    ) -> Result<Vec<AccountLedgerEditModel>, sqlx::Error> {
        let mut tx: sqlx::Transaction<'_, sqlx::Postgres> = self.pool.begin().await?;

        let updated = sqlx::query_as::<_, AccountLedgerEditModel>(
            r#"
            UPDATE account_ledger AS al
            SET
                charge_title = COALESCE($1, al.charge_title),
                charge_description = COALESCE($2, al.charge_description),
                amount = COALESCE($3, al.amount),
                charge_type_id = COALESCE($4::uuid, al.charge_type_id),
                date_updated = NOW()
            WHERE al.id = $5::uuid
            RETURNING
                al.id::text AS id,
                al.charge_title AS payment_title,
                al.charge_description AS payment_description,
                al.amount,
                (
                    SELECT ct.charge_type
                    FROM charge_types ct
                    WHERE ct.id = al.charge_type_id
                ) AS charge_type
            "#,
        )
        .bind(&edited_charge.payment_title)
        .bind(&edited_charge.payment_description)
        .bind(&edited_charge.amount)
        .bind(&edited_charge.charge_type_id)
        .bind(&edited_charge.id)
        .fetch_one(&mut *tx)
        .await?;

        tx.commit().await?;

        Ok(vec![updated])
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
    
    // Done
    pub async fn batch_add_charge(&self, charges: &Vec<AddAccountLedgerModel>) -> Result<bool, sqlx::Error> {

        let mut qb: QueryBuilder<Postgres> = QueryBuilder::new("INSERT INTO account_ledger (
                charge_title,
                charge_description,
                amount,
                date_updated,
                charge_type_id)");
        
        qb.push_values(charges, |mut b, charge| {
            b.push_bind(&charge.payment_title)
                .push_bind(&charge.payment_description)
                .push_bind(&charge.amount)
                .push_bind("NOW()")
                .push_bind(&charge.charge_type_id);
        });

        qb.build().fetch_all(&self.pool).await?;

        Ok(true)
    }

    pub async fn add_charge(
        &self,
        charge: &AddAccountLedgerModel,
    ) -> Result<AccountLedgerModel, sqlx::Error> {

        let mut tx: PgTransaction<'_> = self.pool.begin().await?;

        let added_charge: AccountLedgerModel = sqlx::query_as("r# INSERT INTO account_ledger (charge_title, charge_description, amount, charge_type_id,
            date_created, date_updated
        )
        VALUES ($1, $2, $3, $4::uuid, NOW(), NOW())
            RETURNING al.id::text AS id,
                al.charge_title AS payment_title,
                al.charge_description AS payment_description,
                al.amount,
                (
                    SELECT ct.charge_type
                    FROM charge_types ct
                    WHERE ct.id = al.charge_type_id
                ) AS charge_type,
                al.date_created")
        .bind(&charge.payment_title)
        .bind(&charge.payment_description)
        .bind(&charge.amount)
        .bind(&charge.charge_type_id)
        .fetch_one(&mut *tx)
        .await?; 

        tx.commit().await?;

        Ok(added_charge)
    }

    // Done
    pub async fn batch_edit_charge(
        &self,
        charges: &[AccountLedgerEditModal],
    ) -> Result<Vec<AccountLedgerEditModel>, sqlx::Error> {
        if charges.is_empty() {
            return Ok(vec![]);
        }

        let mut tx = self.pool.begin().await?;
        let mut updated = Vec::with_capacity(charges.len());

        for charge in charges {
            let row = sqlx::query_as::<_, AccountLedgerEditModel>(
                r#"
                UPDATE account_ledger AS al
                SET
                    charge_title = COALESCE($1, al.charge_title),
                    charge_description = COALESCE($2, al.charge_description),
                    amount = COALESCE($3, al.amount),
                    charge_type_id = COALESCE($4::uuid, al.charge_type_id),
                    date_updated = NOW()
                WHERE al.id = $5::uuid
                RETURNING
                    al.id::text AS id,
                    al.charge_title AS payment_title,
                    al.charge_description AS payment_description,
                    al.amount,
                    (
                        SELECT ct.charge_type
                        FROM charge_types ct
                        WHERE ct.id = al.charge_type_id
                    ) AS charge_type
                "#,
            )
            .bind(&charge.payment_title)
            .bind(&charge.payment_description)
            .bind(&charge.amount)
            .bind(&charge.charge_type_id)
            .bind(&charge.id)
            .fetch_one(&mut *tx)
            .await?;

            updated.push(row);
        }

        tx.commit().await?;

        Ok(updated)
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