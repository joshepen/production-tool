use crate::db::blueprints::lock_parts;
use crate::db::statuses::StatusIds;
use crate::db::work_orders::refresh;
use sqlx::{query, query_as};

#[derive(serde::Deserialize)]
pub struct InventoryUpdate {
    pub quantity: i32,
}

/// A part seen as stock.
#[derive(serde::Serialize)]
pub struct InventoryItem {
    /// The id of the part.
    pub id: i32,
    pub part_name: String,
    pub description: Option<String>,
    /// How many are on hand, including the allocated ones.
    pub quantity: i32,
    /// How many are set aside for operations that aren't completed yet.
    pub allocated: i64,
}

pub async fn get_inventory_items(
    pool: &sqlx::MySqlPool,
) -> Result<Vec<InventoryItem>, sqlx::Error> {
    let items = query_as!(
        InventoryItem,
        "SELECT p.id AS `id!`, p.name AS `part_name!`, p.description, p.on_hand AS `quantity!`,
           CAST(COALESCE((SELECT SUM(op.allocated) FROM operation_parts op
             WHERE op.part_id = p.id), 0) AS SIGNED) AS `allocated!: i64`
         FROM parts p
         ORDER BY p.name"
    )
    .fetch_all(pool)
    .await?;
    return Ok(items);
}

pub async fn get_inventory_item(
    pool: &sqlx::MySqlPool,
    id: i32,
) -> Result<InventoryItem, sqlx::Error> {
    let item = query_as!(
        InventoryItem,
        "SELECT p.id AS `id!`, p.name AS `part_name!`, p.description, p.on_hand AS `quantity!`,
           CAST(COALESCE((SELECT SUM(op.allocated) FROM operation_parts op
             WHERE op.part_id = p.id), 0) AS SIGNED) AS `allocated!: i64`
         FROM parts p
         WHERE p.id = ?",
        id
    )
    .fetch_one(pool)
    .await?;
    return Ok(item);
}

pub async fn update_inventory_item(
    pool: &sqlx::MySqlPool,
    id: i32,
    item: &InventoryUpdate,
) -> Result<(), sqlx::Error> {
    let statuses = StatusIds::load(pool).await?;
    let mut tx = pool.begin().await?;
    lock_parts(&mut tx).await?;
    let result = query!(
        "UPDATE parts SET on_hand = ? WHERE id = ?",
        item.quantity,
        id
    )
    .execute(&mut *tx)
    .await?;
    if result.rows_affected() == 0 {
        return Err(sqlx::Error::RowNotFound);
    }
    refresh(&mut tx, &statuses).await?;
    tx.commit().await?;

    return Ok(());
}
