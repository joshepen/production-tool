use crate::db::ChangeError;
use crate::db::blueprints::{self, Blueprint};
use sqlx::{query, query_as, query_scalar};

#[derive(serde::Deserialize)]
pub struct NewPart {
    pub name: String,
    pub description: Option<String>,
    pub is_final_product: bool,
    pub blueprint: Blueprint,
}

#[derive(serde::Serialize)]
pub struct Part {
    pub id: i32,
    pub name: String,
    /// Whether it can be ordered.
    pub is_final_product: bool,
}

#[derive(serde::Serialize)]
pub struct PartDetails {
    pub id: i32,
    pub name: String,
    pub description: Option<String>,
    pub is_final_product: bool,
}

#[derive(serde::Serialize)]
pub struct PrettyPart {
    pub id: i32,
    pub name: String,
    pub description: Option<String>,
    pub is_final_product: bool,
    pub work_centers: String,
    pub needed_parts: String,
}

pub async fn get_part(pool: &sqlx::MySqlPool, id: i32) -> Result<PartDetails, sqlx::Error> {
    let part = query_as!(
        PartDetails,
        "SELECT p.id, p.name, p.description, p.is_final_product AS `is_final_product!: bool`
         FROM parts p WHERE p.id = ?",
        id
    )
    .fetch_one(pool)
    .await?;
    return Ok(part);
}

pub async fn get_parts(pool: &sqlx::MySqlPool) -> Result<Vec<Part>, sqlx::Error> {
    let parts = query_as!(
        Part,
        "SELECT p.id, p.name, p.is_final_product AS `is_final_product!: bool` FROM parts p"
    )
    .fetch_all(pool)
    .await?;

    return Ok(parts);
}

pub async fn get_pretty_parts(pool: &sqlx::MySqlPool) -> Result<Vec<PrettyPart>, sqlx::Error> {
    let parts = query_as!(
        PrettyPart,
        "SELECT p.id, p.name, p.description, p.is_final_product AS `is_final_product!: bool`,
           COALESCE((SELECT GROUP_CONCAT(wc.name ORDER BY bo.step_order SEPARATOR ', ')
             FROM blueprint_operations bo JOIN work_centers wc ON bo.work_center_id = wc.id
             WHERE bo.blueprint_id = b.id), '') AS `work_centers!: String`,
           COALESCE((SELECT GROUP_CONCAT(IF(n.quantity = 1, n.name, CONCAT(n.quantity, ' × ', n.name))
                                         ORDER BY n.name SEPARATOR ', ')
             FROM (SELECT bp.blueprint_id, np.name, SUM(bp.quantity) AS quantity
                   FROM blueprint_parts bp JOIN parts np ON bp.part_id = np.id
                   GROUP BY bp.blueprint_id, np.id, np.name) n
             WHERE n.blueprint_id = b.id), '') AS `needed_parts!: String`
         FROM parts p
         LEFT JOIN blueprints b ON b.part_id = p.id
         ORDER BY p.id"
    )
    .fetch_all(pool)
    .await?;

    return Ok(parts);
}

pub async fn create_part(pool: &sqlx::MySqlPool, p: &NewPart) -> Result<u64, ChangeError> {
    let mut tx = pool.begin().await?;
    let part_id = query!(
        "INSERT INTO parts (name, description, is_final_product) VALUES (?, ?, ?)",
        p.name,
        p.description,
        p.is_final_product
    )
    .execute(&mut *tx)
    .await?
    .last_insert_id();
    blueprints::save(&mut tx, part_id as i32, &p.blueprint).await?;
    tx.commit().await?;

    return Ok(part_id);
}

pub async fn update_part(pool: &sqlx::MySqlPool, id: i32, p: &NewPart) -> Result<(), ChangeError> {
    let mut tx = pool.begin().await?;
    blueprints::lock_parts(&mut tx).await?;
    let result = query!(
        "UPDATE parts SET name = ?, description = ?, is_final_product = ? WHERE id = ?",
        p.name,
        p.description,
        p.is_final_product,
        id
    )
    .execute(&mut *tx)
    .await?;
    if result.rows_affected() == 0 {
        return Err(sqlx::Error::RowNotFound.into());
    }
    blueprints::save(&mut tx, id, &p.blueprint).await?;
    tx.commit().await?;

    return Ok(());
}

/// Deletes a part. One that is still in stock is refused, so its count isn't lost.
pub async fn delete_part(pool: &sqlx::MySqlPool, id: i32) -> Result<(), ChangeError> {
    let mut tx = pool.begin().await?;
    let on_hand = query_scalar!("SELECT on_hand FROM parts WHERE id = ? FOR UPDATE", id)
        .fetch_one(&mut *tx)
        .await?;
    if on_hand > 0 {
        return Err(ChangeError::Conflict(
            "This part is still in stock, so it can't be deleted.",
        ));
    }
    query!("DELETE FROM parts WHERE id = ?", id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;

    return Ok(());
}
