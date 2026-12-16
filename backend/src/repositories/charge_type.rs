use sqlx::PgPool;

use crate::models::charge_type::{
    AddChargeTypeModel, ChargeTypeModel, EditChargeTypeInput, EditChargeTypeOutput,
};

#[derive(Clone)]
pub struct ChargeTypeRepository {
    pool: PgPool,
}

impl ChargeTypeRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn get_charge_types(&self) -> Result<Vec<ChargeTypeModel>, sqlx::Error> {
        sqlx::query_as::<_, ChargeTypeModel>(
            r#"
            SELECT id::text AS id, charge_type
            FROM charge_types
            ORDER BY charge_type ASC
            "#,
        )
        .fetch_all(&self.pool)
        .await
    }

    pub async fn get_charge_type(&self, id: &str) -> Result<Option<ChargeTypeModel>, sqlx::Error> {
        sqlx::query_as::<_, ChargeTypeModel>(
            r#"
            SELECT id::text AS id, charge_type
            FROM charge_types
            WHERE id = $1::uuid
            "#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
    }

    pub async fn add_charge_type(
        &self,
        input: &AddChargeTypeModel,
    ) -> Result<ChargeTypeModel, sqlx::Error> {
        sqlx::query_as::<_, ChargeTypeModel>(
            r#"
            INSERT INTO charge_types (charge_type)
            VALUES ($1)
            RETURNING id::text AS id, charge_type
            "#,
        )
        .bind(&input.charge_type)
        .fetch_one(&self.pool)
        .await
    }

    pub async fn edit_charge_types(
        &self,
        updates: &[EditChargeTypeInput],
    ) -> Result<Vec<EditChargeTypeOutput>, sqlx::Error> {
        if updates.is_empty() {
            return Ok(vec![]);
        }

        let mut tx = self.pool.begin().await?;
        let mut edited = Vec::with_capacity(updates.len());

        for item in updates {
            let row = sqlx::query_as::<_, EditChargeTypeOutput>(
                r#"
                UPDATE charge_types AS ct
                SET charge_type = COALESCE($1, ct.charge_type)
                WHERE ct.id = $2::uuid
                RETURNING ct.id::text AS id, ct.charge_type
                "#,
            )
            .bind(&item.charge_type)
            .bind(&item.id)
            .fetch_one(&mut *tx)
            .await?;

            edited.push(row);
        }

        tx.commit().await?;

        Ok(edited)
    }

    pub async fn delete_charge_types(&self, ids: &[String]) -> Result<Vec<String>, sqlx::Error> {
        if ids.is_empty() {
            return Ok(vec![]);
        }

        let mut tx = self.pool.begin().await?;

        let deleted_ids = sqlx::query_scalar::<_, String>(
            r#"
            DELETE FROM charge_types
            WHERE id::text = ANY($1)
            RETURNING id::text
            "#,
        )
        .bind(ids)
        .fetch_all(&mut *tx)
        .await?;

        tx.commit().await?;

        Ok(deleted_ids)
    }
}