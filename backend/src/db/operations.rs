use crate::db::ChangeError;
use crate::db::blueprints::lock_parts;
use crate::db::statuses::{StatusIds, get_status_id_by_name};
use crate::db::work_orders::refresh;
use chrono::{DateTime, Utc};
use sqlx::{MySqlConnection, query, query_as};

#[derive(serde::Serialize)]
pub struct Operation {
    pub id: i32,
    pub work_order_id: i32,
    pub step_order: i32,
    pub work_center_id: i32,
    pub status_id: i32,
    pub assignee_id: Option<i32>,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
}

#[derive(serde::Serialize)]
pub struct PrettyOperation {
    pub id: i32,
    pub work_order_id: i32,
    /// The part the work order makes.
    pub item_name: String,
    pub step_order: i32,
    pub work_center_id: i32,
    pub work_center_name: String,
    pub status_id: i32,
    pub status_name: String,
    pub assignee_id: Option<i32>,
    pub assignee_name: Option<String>,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    /// The parts it is short of, comma separated.
    pub waiting_on: String,
    /// How many earlier operations of the work order are unfinished.
    pub unfinished_earlier: i64,
}

/// An operation as its assignee sees it, with what is keeping it from being worked on.
#[derive(serde::Serialize)]
pub struct MyOperation {
    pub id: i32,
    pub work_order_id: i32,
    /// The part the work order makes.
    pub item_name: String,
    pub step_order: i32,
    pub work_center_name: String,
    pub status_name: String,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    /// The parts it is short of, comma separated.
    pub waiting_on: String,
    /// How many earlier operations of the work order are unfinished.
    pub unfinished_earlier: i64,
}

/// The operations of a work order, or of every work order when the id is 0.
pub async fn get_pretty_operations(
    pool: &sqlx::MySqlPool,
    work_order_id: i32,
) -> Result<Vec<PrettyOperation>, sqlx::Error> {
    let operations = query_as!(
        PrettyOperation,
        "SELECT o.id AS `id!`,
                o.work_order_id AS `work_order_id!`,
                pa.name AS item_name,
                o.step_order AS `step_order!`,
                o.work_center_id AS `work_center_id!`,
                wc.name AS work_center_name,
                o.status_id AS `status_id!`,
                s.name AS status_name,
                o.assignee_id,
                u.first_name AS assignee_name,
                o.started_at,
                o.completed_at,
                COALESCE((SELECT GROUP_CONCAT(ps.label ORDER BY ps.part_name SEPARATOR ', ')
                          FROM operation_part_status ps
                          WHERE ps.operation_id = o.id AND NOT ps.ready), '')
                    AS `waiting_on!: String`,
                (SELECT COUNT(*)
                 FROM operations e
                 JOIN statuses es ON e.status_id = es.id
                 WHERE e.work_order_id = o.work_order_id
                   AND e.step_order < o.step_order
                   AND es.name != 'Completed') AS `unfinished_earlier!: i64`
         FROM operations o
         JOIN work_orders wo ON o.work_order_id = wo.id
         JOIN parts pa ON wo.part_id = pa.id
         JOIN work_centers wc ON o.work_center_id = wc.id
         JOIN statuses s ON o.status_id = s.id
         LEFT JOIN users u ON o.assignee_id = u.id
         WHERE (? = 0 OR o.work_order_id = ?)
         ORDER BY o.work_order_id, o.step_order",
        work_order_id,
        work_order_id
    )
    .fetch_all(pool)
    .await?;
    return Ok(operations);
}

/// The operations assigned to a user.
pub async fn get_my_operations(
    pool: &sqlx::MySqlPool,
    user_id: i32,
) -> Result<Vec<MyOperation>, sqlx::Error> {
    let operations = query_as!(
        MyOperation,
        "SELECT o.id AS `id!`,
                o.work_order_id AS `work_order_id!`,
                pa.name AS item_name,
                o.step_order AS `step_order!`,
                wc.name AS work_center_name,
                s.name AS status_name,
                o.started_at,
                o.completed_at,
                COALESCE((SELECT GROUP_CONCAT(ps.label ORDER BY ps.part_name SEPARATOR ', ')
                          FROM operation_part_status ps
                          WHERE ps.operation_id = o.id AND NOT ps.ready), '')
                    AS `waiting_on!: String`,
                (SELECT COUNT(*)
                 FROM operations e
                 JOIN statuses es ON e.status_id = es.id
                 WHERE e.work_order_id = o.work_order_id
                   AND e.step_order < o.step_order
                   AND es.name != 'Completed') AS `unfinished_earlier!: i64`
         FROM operations o
         JOIN work_orders wo ON o.work_order_id = wo.id
         JOIN parts pa ON wo.part_id = pa.id
         JOIN work_centers wc ON o.work_center_id = wc.id
         JOIN statuses s ON o.status_id = s.id
         WHERE o.assignee_id = ?
         ORDER BY o.work_order_id, o.step_order",
        user_id
    )
    .fetch_all(pool)
    .await?;
    return Ok(operations);
}

pub async fn get_operation(pool: &sqlx::MySqlPool, id: i32) -> Result<Operation, sqlx::Error> {
    let operation = query_as!(
        Operation,
        "SELECT id, work_order_id, step_order, work_center_id, status_id, assignee_id, started_at, completed_at
         FROM operations WHERE id = ?",
        id
    )
    .fetch_one(pool)
    .await?;
    return Ok(operation);
}

pub async fn start_operation(pool: &sqlx::MySqlPool, id: i32) -> Result<(), ChangeError> {
    let status_id = get_status_id_by_name(pool, "In Progress").await?;
    return set_operation_status(pool, id, status_id).await;
}

pub async fn complete_operation(pool: &sqlx::MySqlPool, id: i32) -> Result<(), ChangeError> {
    let status_id = get_status_id_by_name(pool, "Completed").await?;
    return set_operation_status(pool, id, status_id).await;
}

/// Every status change of an operation goes through here, so that the work order
/// and product order always follow. An operation can only be started or completed
/// once the parts its step needs are ready and all earlier operations of its work
/// order are completed. Completing it takes its parts out of the stock.
/// Reopening it doesn't bring them back, so completing it again takes no more.
pub async fn set_operation_status(
    pool: &sqlx::MySqlPool,
    id: i32,
    status_id: i32,
) -> Result<(), ChangeError> {
    let statuses = StatusIds::load(pool).await?;
    let parent = query!(
        "SELECT o.work_order_id, o.step_order, wo.product_order_id
         FROM operations o JOIN work_orders wo ON o.work_order_id = wo.id
         WHERE o.id = ?",
        id
    )
    .fetch_one(pool)
    .await?;

    let mut tx = pool.begin().await?;

    // Without this, two operations completed at once could each miss that the
    // other is done, or take the same stock.
    lock_parts(&mut tx).await?;

    let completing = status_id == statuses.completed;
    let starting = status_id == statuses.in_progress;
    if starting || completing {
        let missing = query!(
            "SELECT COUNT(*) AS cnt FROM operation_part_status
             WHERE operation_id = ? AND NOT ready",
            id
        )
        .fetch_one(&mut *tx)
        .await?;
        if missing.cnt > 0 {
            return Err(ChangeError::Conflict(
                "The parts this operation needs are not ready yet.",
            ));
        }
        let earlier = query!(
            "SELECT COUNT(*) AS cnt FROM operations
             WHERE work_order_id = ? AND step_order < ? AND status_id != ?",
            parent.work_order_id,
            parent.step_order,
            statuses.completed
        )
        .fetch_one(&mut *tx)
        .await?;
        if earlier.cnt > 0 {
            return Err(ChangeError::Conflict(
                "The earlier operations must be completed first.",
            ));
        }
    }

    let result = query!(
        "UPDATE operations SET
            status_id = ?,
            started_at = CASE WHEN ? THEN NULL
                              WHEN ? THEN COALESCE(started_at, CURRENT_TIMESTAMP)
                              ELSE started_at END,
            completed_at = CASE WHEN ? THEN COALESCE(completed_at, CURRENT_TIMESTAMP) ELSE NULL END
         WHERE id = ?",
        status_id,
        status_id == statuses.not_started,
        starting,
        completing,
        id
    )
    .execute(&mut *tx)
    .await?;
    if result.rows_affected() == 0 {
        return Err(sqlx::Error::RowNotFound.into());
    }

    if completing {
        query!(
            "UPDATE parts p
             JOIN operation_parts op ON op.part_id = p.id
             SET p.on_hand = p.on_hand - op.quantity
             WHERE op.operation_id = ? AND NOT op.consumed",
            id
        )
        .execute(&mut *tx)
        .await?;
        query!(
            "UPDATE operation_parts SET consumed = TRUE, allocated = 0
             WHERE operation_id = ?",
            id
        )
        .execute(&mut *tx)
        .await?;
    }

    update_parents(
        &mut tx,
        parent.work_order_id,
        parent.product_order_id,
        &statuses,
    )
    .await?;
    tx.commit().await?;
    return Ok(());
}

/// Sets the work order's status and times from its operations, then updates the
/// stock allocations and waiting work orders. When that completes or reopens the
/// work order, the parts it makes go into or back out of the stock (except the
/// ordered part, which goes to the customer), and the product order's status follows.
async fn update_parents(
    conn: &mut MySqlConnection,
    work_order_id: i32,
    product_order_id: i32,
    statuses: &StatusIds,
) -> Result<(), ChangeError> {
    let previous = query!(
        "SELECT wo.status_id, wo.part_id, wo.quantity, wo.part_id != po.part_id AS `stocked!: bool`
         FROM work_orders wo JOIN product_orders po ON wo.product_order_id = po.id
         WHERE wo.id = ?",
        work_order_id
    )
    .fetch_one(&mut *conn)
    .await?;

    let operations = query!(
        "SELECT status_id, started_at FROM operations WHERE work_order_id = ?",
        work_order_id
    )
    .fetch_all(&mut *conn)
    .await?;

    let completed = operations.iter().all(|o| o.status_id == statuses.completed);
    let active = operations
        .iter()
        .any(|o| [statuses.in_progress, statuses.completed].contains(&o.status_id));
    let status_id = if completed {
        statuses.completed
    } else if active {
        statuses.in_progress
    } else {
        statuses.not_started
    };
    let started_at = operations.iter().filter_map(|o| o.started_at).min();

    query!(
        "UPDATE work_orders SET
            status_id = ?,
            started_at = ?,
            completed_at = CASE WHEN ? THEN COALESCE(completed_at, CURRENT_TIMESTAMP) ELSE NULL END
         WHERE id = ?",
        status_id,
        started_at,
        completed,
        work_order_id
    )
    .execute(&mut *conn)
    .await?;

    let was_completed = previous.status_id == statuses.completed;
    if previous.stocked && completed && !was_completed {
        query!(
            "UPDATE parts SET on_hand = on_hand + ? WHERE id = ?",
            previous.quantity,
            previous.part_id
        )
        .execute(&mut *conn)
        .await?;
    } else if previous.stocked && !completed && was_completed {
        // Affects no row if the parts are gone.
        let taken_back = query!(
            "UPDATE parts SET on_hand = on_hand - ?
             WHERE id = ? AND on_hand >= ?
               AND NOT EXISTS (SELECT 1
                               FROM operation_parts op
                               JOIN operations o ON o.id = op.operation_id
                               JOIN work_orders wo ON wo.id = o.work_order_id
                               WHERE wo.product_order_id = ? AND op.part_id = parts.id
                                 AND op.consumed)",
            previous.quantity,
            previous.part_id,
            previous.quantity,
            product_order_id
        )
        .execute(&mut *conn)
        .await?;
        if taken_back.rows_affected() == 0 {
            return Err(ChangeError::Conflict(
                "The parts this work order made have already been used, so it can't be reopened.",
            ));
        }
    }

    refresh(&mut *conn, statuses).await?;

    if completed && !was_completed {
        let remaining = query!(
            "SELECT COUNT(*) AS cnt FROM work_orders WHERE product_order_id = ? AND status_id != ?",
            product_order_id,
            statuses.completed
        )
        .fetch_one(&mut *conn)
        .await?;
        if remaining.cnt == 0 {
            query!(
                "UPDATE product_orders SET status_id = ? WHERE id = ?",
                statuses.completed,
                product_order_id
            )
            .execute(&mut *conn)
            .await?;
        }
    } else if !completed && was_completed {
        query!(
            "UPDATE product_orders SET status_id = ? WHERE id = ? AND status_id = ?",
            statuses.in_progress,
            product_order_id,
            statuses.completed
        )
        .execute(&mut *conn)
        .await?;
    }

    return Ok(());
}

pub async fn update_operation_assignee(
    pool: &sqlx::MySqlPool,
    id: i32,
    assignee_id: Option<i32>,
) -> Result<(), sqlx::Error> {
    let result = query!(
        "UPDATE operations SET assignee_id = ? WHERE id = ?",
        assignee_id,
        id
    )
    .execute(pool)
    .await?;

    match result.rows_affected() {
        0 => Err(sqlx::Error::RowNotFound),
        _ => Ok(()),
    }
}
