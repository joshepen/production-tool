use crate::db::ChangeError;
use crate::db::blueprints;
use crate::db::statuses::StatusIds;
use chrono::{DateTime, Utc};
use sqlx::{MySqlConnection, query, query_as};

#[derive(serde::Deserialize)]
pub struct NewWorkOrder {
    pub product_order_id: i32,
}

#[derive(serde::Serialize)]
pub struct WorkOrder {
    pub id: i32,
    pub product_order_id: i32,
    /// The part it makes.
    pub part_id: i32,
    pub quantity: i32,
    pub status_id: i32,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
}

#[derive(serde::Serialize)]
pub struct PrettyWorkOrder {
    pub id: i32,
    pub product_order_id: i32,
    pub product_order_address: String,
    /// The name of the ordered part.
    pub product_name: String,
    pub part_id: i32,
    /// The name of the part it makes.
    pub item_name: String,
    pub quantity: i32,
    /// The parts its next operation is short of, comma separated.
    pub waiting_on: String,
    pub status_id: i32,
    pub status_name: String,
    pub operation_count: i64,
    pub completed_operations: i64,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
}

#[derive(serde::Serialize)]
pub struct WorkOrderPart {
    pub part_id: i32,
    pub part_name: String,
    /// The step the parts are used at.
    pub step_order: i32,
    pub quantity: i32,
    /// How many are set aside from stock.
    pub allocated: i32,
    /// Whether the step has been completed, using the parts up.
    pub consumed: bool,
    /// The work order making the part, or `None` if the part is bought in.
    pub work_order_id: Option<i32>,
    pub work_order_status: Option<String>,
}

pub async fn get_work_orders(
    pool: &sqlx::MySqlPool,
    product_order_id: i32,
) -> Result<Vec<WorkOrder>, sqlx::Error> {
    let work_orders = query_as!(
        WorkOrder,
        "SELECT id, product_order_id, part_id, quantity, status_id, started_at, completed_at
         FROM work_orders WHERE product_order_id = ? ORDER BY id",
        product_order_id
    )
    .fetch_all(pool)
    .await?;
    return Ok(work_orders);
}

/// Work orders with joined names. A filter of 0 means no filter.
async fn select_pretty(
    pool: &sqlx::MySqlPool,
    product_order_id: i32,
    id: i32,
) -> Result<Vec<PrettyWorkOrder>, sqlx::Error> {
    let work_orders = query_as!(
        PrettyWorkOrder,
        "SELECT wo.id AS `id!`,
                wo.product_order_id AS `product_order_id!`,
                po.address AS product_order_address,
                pr.name AS product_name,
                wo.part_id AS `part_id!`,
                pa.name AS item_name,
                wo.quantity AS `quantity!`,
                COALESCE((SELECT GROUP_CONCAT(ps.label ORDER BY ps.part_name SEPARATOR ', ')
                 FROM operation_part_status ps
                 WHERE ps.work_order_id = wo.id AND NOT ps.ready
                   AND ps.step_order = (SELECT MIN(o.step_order)
                                        FROM operations o JOIN statuses os ON o.status_id = os.id
                                        WHERE o.work_order_id = wo.id AND os.name != 'Completed')), '')
                    AS `waiting_on!: String`,
                wo.status_id AS `status_id!`,
                s.name AS status_name,
                (SELECT COUNT(*) FROM operations o
                 WHERE o.work_order_id = wo.id) AS `operation_count!: i64`,
                (SELECT COUNT(*) FROM operations o JOIN statuses os ON o.status_id = os.id
                 WHERE o.work_order_id = wo.id AND os.name = 'Completed') AS `completed_operations!: i64`,
                wo.started_at,
                wo.completed_at
         FROM work_orders wo
         JOIN product_orders po ON wo.product_order_id = po.id
         JOIN parts pr ON po.part_id = pr.id
         JOIN parts pa ON wo.part_id = pa.id
         JOIN statuses s ON wo.status_id = s.id
         WHERE (? = 0 OR wo.product_order_id = ?) AND (? = 0 OR wo.id = ?)
         ORDER BY wo.id",
        product_order_id,
        product_order_id,
        id,
        id
    )
    .fetch_all(pool)
    .await?;
    return Ok(work_orders);
}

pub async fn get_pretty_work_orders(
    pool: &sqlx::MySqlPool,
    product_order_id: i32,
) -> Result<Vec<PrettyWorkOrder>, sqlx::Error> {
    return select_pretty(pool, product_order_id, 0).await;
}

pub async fn get_pretty_work_order(
    pool: &sqlx::MySqlPool,
    id: i32,
) -> Result<PrettyWorkOrder, sqlx::Error> {
    if id == 0 {
        return Err(sqlx::Error::RowNotFound);
    }
    return select_pretty(pool, 0, id)
        .await?
        .pop()
        .ok_or(sqlx::Error::RowNotFound);
}

pub async fn get_work_order(pool: &sqlx::MySqlPool, id: i32) -> Result<WorkOrder, sqlx::Error> {
    let work_order = query_as!(
        WorkOrder,
        "SELECT id, product_order_id, part_id, quantity, status_id, started_at, completed_at
         FROM work_orders WHERE id = ?",
        id
    )
    .fetch_one(pool)
    .await?;
    return Ok(work_order);
}

pub async fn get_work_order_parts(
    pool: &sqlx::MySqlPool,
    work_order_id: i32,
) -> Result<Vec<WorkOrderPart>, sqlx::Error> {
    let parts = query_as!(
        WorkOrderPart,
        "SELECT part_id AS `part_id!`,
                part_name AS `part_name!`,
                step_order AS `step_order!`,
                quantity AS `quantity!`,
                allocated AS `allocated!`,
                consumed AS `consumed!: bool`,
                made_by AS `work_order_id?`,
                made_by_status AS `work_order_status?`
         FROM operation_part_status
         WHERE work_order_id = ?
         ORDER BY step_order, part_name",
        work_order_id
    )
    .fetch_all(pool)
    .await?;
    return Ok(parts);
}

/// Adds the work orders that make the part of a product order: one for the part
/// itself and one per needed part that has a blueprint. Each gets its own copy
/// of the blueprint, so later blueprint changes don't affect it. Returns the id
/// of the ordered part's work order, or adds nothing and returns `None` if that
/// part has no blueprint.
pub async fn insert_from_blueprints(
    conn: &mut MySqlConnection,
    product_order_id: i32,
    part_id: i32,
    statuses: &StatusIds,
) -> Result<Option<u64>, ChangeError> {
    let all = blueprints::load_all(&mut *conn).await?;
    let mut last_id = None;

    // The ordered part's work order comes last in the plan.
    for planned in blueprints::plan_work_orders(&all, part_id)? {
        let work_order_id = query!(
            "INSERT INTO work_orders (product_order_id, part_id, quantity, status_id) VALUES (?, ?, ?, ?)",
            product_order_id,
            planned.part_id,
            planned.quantity,
            statuses.not_started
        )
        .execute(&mut *conn)
        .await?
        .last_insert_id();

        for (index, work_center_id) in planned.work_center_ids.iter().enumerate() {
            let step_order = (index + 1) as i32;
            let operation_id = query!(
                "INSERT INTO operations (work_order_id, step_order, work_center_id, status_id) VALUES (?, ?, ?, ?)",
                work_order_id,
                step_order,
                work_center_id,
                statuses.not_started
            )
            .execute(&mut *conn)
            .await?
            .last_insert_id();

            for part in planned.parts.iter().filter(|p| p.step_order == step_order) {
                query!(
                    "INSERT INTO operation_parts (operation_id, part_id, quantity) VALUES (?, ?, ?)",
                    operation_id,
                    part.part_id,
                    part.quantity
                )
                .execute(&mut *conn)
                .await?;
            }
        }
        last_id = Some(work_order_id);
    }

    refresh(&mut *conn, statuses).await?;
    return Ok(last_id);
}

/// Shares out the stock and updates which work orders are waiting for parts.
/// Must run whenever work orders are added or deleted, an operation changes
/// status or stock changes, in a transaction holding `blueprints::lock_parts`.
///
/// A part made in the same product order is reserved for that order: it is allocated
/// before anything else once its work order is completed, and not at all until then.
/// Bought-in parts go to operations in progress first, then to the oldest work
/// orders. A work order that hasn't begun is Waiting while its first
/// operation is short of parts, and Not Started otherwise.
pub async fn refresh(conn: &mut MySqlConnection, statuses: &StatusIds) -> Result<(), sqlx::Error> {
    query!(
        "UPDATE operation_parts op
         LEFT JOIN (SELECT n.operation_id, n.part_id,
                           LEAST(n.quantity, GREATEST(0, p.on_hand - COALESCE(
                               SUM(n.quantity) OVER (
                                   PARTITION BY n.part_id
                                   ORDER BY (maker.id IS NOT NULL) DESC, (o.status_id = ?) DESC,
                                            o.work_order_id, o.step_order
                                   ROWS BETWEEN UNBOUNDED PRECEDING AND 1 PRECEDING), 0))) AS allocated
                    FROM operation_parts n
                    JOIN operations o ON o.id = n.operation_id
                    JOIN work_orders wo ON wo.id = o.work_order_id
                    JOIN parts p ON p.id = n.part_id
                    LEFT JOIN work_orders maker ON maker.product_order_id = wo.product_order_id
                                               AND maker.part_id = n.part_id
                    WHERE NOT n.consumed AND (maker.id IS NULL OR maker.status_id = ?)) a
                ON a.operation_id = op.operation_id AND a.part_id = op.part_id
         SET op.allocated = COALESCE(a.allocated, 0)",
        statuses.in_progress,
        statuses.completed
    )
    .execute(&mut *conn)
    .await?;

    query!(
        "UPDATE work_orders wo
         LEFT JOIN (SELECT DISTINCT work_order_id
                    FROM operation_part_status
                    WHERE step_order = 1 AND NOT ready) short
                ON short.work_order_id = wo.id
         SET wo.status_id = IF(short.work_order_id IS NULL, ?, ?)
         WHERE wo.status_id IN (?, ?)",
        statuses.not_started,
        statuses.waiting,
        statuses.not_started,
        statuses.waiting
    )
    .execute(conn)
    .await?;
    return Ok(());
}

/// Creates the work orders of a product order that has none.
pub async fn create_work_orders(
    pool: &sqlx::MySqlPool,
    wo: &NewWorkOrder,
) -> Result<u64, ChangeError> {
    let statuses = StatusIds::load(pool).await?;

    let mut tx = pool.begin().await?;
    blueprints::lock_parts(&mut tx).await?;
    let order = query!(
        "SELECT part_id FROM product_orders WHERE id = ?",
        wo.product_order_id
    )
    .fetch_one(&mut *tx)
    .await?;

    let existing = query!(
        "SELECT COUNT(*) AS cnt FROM work_orders WHERE product_order_id = ?",
        wo.product_order_id
    )
    .fetch_one(&mut *tx)
    .await?;
    if existing.cnt > 0 {
        return Err(ChangeError::Conflict(
            "The product order already has work orders.",
        ));
    }

    let Some(id) =
        insert_from_blueprints(&mut tx, wo.product_order_id, order.part_id, &statuses).await?
    else {
        return Err(ChangeError::Conflict(
            "The ordered part has no blueprint, so there are no operations to do.",
        ));
    };
    tx.commit().await?;

    return Ok(id);
}

/// The part it made then counts as bought in, so the product order's other work
/// orders take it from stock.
pub async fn delete_work_order(pool: &sqlx::MySqlPool, id: i32) -> Result<(), sqlx::Error> {
    let statuses = StatusIds::load(pool).await?;

    let mut tx = pool.begin().await?;
    blueprints::lock_parts(&mut tx).await?;
    let result = query!("DELETE FROM work_orders WHERE id = ?", id)
        .execute(&mut *tx)
        .await?;
    if result.rows_affected() == 0 {
        return Err(sqlx::Error::RowNotFound);
    }
    refresh(&mut tx, &statuses).await?;
    tx.commit().await?;
    return Ok(());
}
