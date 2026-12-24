use crate::db::ChangeError;
use chrono::{DateTime, Utc};
use sqlx::{MySqlConnection, query, query_as};

#[derive(serde::Deserialize)]
pub struct NewProductOrder {
    pub address: String,
    pub part_id: i32,
}

#[derive(serde::Serialize)]
pub struct ProductOrder {
    pub id: i32,
    pub address: String,
    pub part_id: i32,
    pub status_id: i32,
    pub created_at: DateTime<Utc>,
}

#[derive(serde::Serialize)]
pub struct PrettyProductOrder {
    pub id: i32,
    pub address: String,
    pub part_id: i32,
    /// The name of the ordered part.
    pub product_name: String,
    pub status_id: i32,
    pub status_name: String,
    pub created_at: DateTime<Utc>,
}

pub async fn get_product_order(
    pool: &sqlx::MySqlPool,
    id: i32,
) -> Result<ProductOrder, sqlx::Error> {
    let product_order = query_as!(
        ProductOrder,
        "SELECT o.id, o.address, o.part_id, o.status_id, o.created_at FROM product_orders o WHERE o.id = ?",
        id
    )
    .fetch_one(pool)
    .await?;
    return Ok(product_order);
}

pub async fn get_product_orders(pool: &sqlx::MySqlPool) -> Result<Vec<ProductOrder>, sqlx::Error> {
    let product_orders = query_as!(
        ProductOrder,
        "SELECT o.id, o.address, o.part_id, o.status_id, o.created_at FROM product_orders o ORDER BY o.status_id ASC"
    )
    .fetch_all(pool)
    .await?;
    return Ok(product_orders);
}

pub async fn get_pretty_product_orders(
    pool: &sqlx::MySqlPool,
) -> Result<Vec<PrettyProductOrder>, sqlx::Error> {
    let product_orders = query_as!(
        PrettyProductOrder,
        "SELECT o.id, o.address, o.part_id, p.name as product_name, o.status_id, s.name as status_name, o.created_at FROM product_orders o JOIN parts p on o.part_id = p.id JOIN statuses s ON o.status_id = s.id ORDER BY o.status_id ASC"
    )
    .fetch_all(pool)
    .await?;
    return Ok(product_orders);
}

pub async fn get_product_orders_by_status(
    pool: &sqlx::MySqlPool,
    status_id: i32,
) -> Result<Vec<ProductOrder>, sqlx::Error> {
    let product_orders = query_as!(
        ProductOrder,
        "SELECT o.id, o.address, o.part_id, o.status_id, o.created_at FROM product_orders o WHERE o.status_id = ?", status_id
    )
    .fetch_all(pool)
    .await?;
    return Ok(product_orders);
}

pub async fn get_pretty_product_orders_by_status(
    pool: &sqlx::MySqlPool,
    status_id: i32,
) -> Result<Vec<PrettyProductOrder>, sqlx::Error> {
    let product_orders = query_as!(
        PrettyProductOrder,
        "SELECT o.id, o.address, o.part_id, p.name as product_name, o.status_id, s.name as status_name, o.created_at FROM product_orders o JOIN parts p on o.part_id = p.id JOIN statuses s ON o.status_id = s.id WHERE o.status_id = ? ORDER BY o.status_id ASC", status_id
    )
    .fetch_all(pool)
    .await?;
    return Ok(product_orders);
}

/// Only final products can be ordered. A part that doesn't exist is left to the
/// foreign key to reject.
async fn ensure_final_product(conn: &mut MySqlConnection, part_id: i32) -> Result<(), ChangeError> {
    let part = query!(
        "SELECT is_final_product AS `is_final_product!: bool` FROM parts WHERE id = ? FOR SHARE",
        part_id
    )
    .fetch_optional(conn)
    .await?;
    if part.is_some_and(|p| !p.is_final_product) {
        return Err(ChangeError::Conflict(
            "Only a final product can be ordered.",
        ));
    }
    return Ok(());
}

pub async fn create_product_order(
    pool: &sqlx::MySqlPool,
    po: &NewProductOrder,
) -> Result<u64, ChangeError> {
    let statuses = crate::db::statuses::StatusIds::load(pool).await?;
    let mut conn = pool.begin().await?;
    crate::db::blueprints::lock_parts(&mut conn).await?;

    ensure_final_product(&mut conn, po.part_id).await?;

    let result = query!(
        "INSERT INTO product_orders (address, part_id, status_id) VALUES (?, ?, ?)",
        po.address,
        po.part_id,
        statuses.not_started
    )
    .execute(&mut *conn)
    .await?;

    let product_order_id = result.last_insert_id();

    // The order gets no work orders if the ordered part has no blueprint.
    crate::db::work_orders::insert_from_blueprints(
        &mut conn,
        product_order_id as i32,
        po.part_id,
        &statuses,
    )
    .await?;

    conn.commit().await?;

    return Ok(product_order_id);
}

/// Frees the stock allocated to the order's operations for other work orders.
pub async fn delete_product_order(pool: &sqlx::MySqlPool, id: i32) -> Result<(), sqlx::Error> {
    let statuses = crate::db::statuses::StatusIds::load(pool).await?;
    let mut tx = pool.begin().await?;
    crate::db::blueprints::lock_parts(&mut tx).await?;
    let result = query!("DELETE FROM product_orders WHERE id = ?", id)
        .execute(&mut *tx)
        .await?;
    if result.rows_affected() == 0 {
        return Err(sqlx::Error::RowNotFound);
    }
    crate::db::work_orders::refresh(&mut tx, &statuses).await?;
    tx.commit().await?;
    return Ok(());
}

pub async fn set_po_status(
    pool: &sqlx::MySqlPool,
    id: i32,
    status_id: i32,
) -> Result<(), sqlx::Error> {
    query!(
        "UPDATE product_orders SET status_id = ? WHERE id = ?",
        status_id,
        id
    )
    .execute(pool)
    .await?;
    return Ok(());
}

pub async fn update_product_order(
    pool: &sqlx::MySqlPool,
    id: i32,
    po: &NewProductOrder,
) -> Result<(), ChangeError> {
    let mut tx = pool.begin().await?;
    crate::db::blueprints::lock_parts(&mut tx).await?;
    let current = query!(
        "SELECT part_id FROM product_orders WHERE id = ? FOR UPDATE",
        id
    )
    .fetch_one(&mut *tx)
    .await?;
    // An order keeps its part even if that is no longer a final product.
    if po.part_id != current.part_id {
        ensure_final_product(&mut tx, po.part_id).await?;
    }
    query!(
        "UPDATE product_orders SET address = ?, part_id = ? WHERE id = ?",
        po.address,
        po.part_id,
        id
    )
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    return Ok(());
}
