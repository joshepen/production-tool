use serde;
use sqlx::{query, query_as};

#[derive(serde::Deserialize)]
pub struct NewStatus {
    pub name: String,
}

#[derive(serde::Serialize)]
pub struct Status {
    pub id: i32,
    pub name: String,
}

/// The statuses the backend sets or checks itself.
pub struct StatusIds {
    pub not_started: i32,
    pub waiting: i32,
    pub in_progress: i32,
    pub completed: i32,
}

impl StatusIds {
    pub async fn load(pool: &sqlx::MySqlPool) -> Result<Self, sqlx::Error> {
        return Ok(StatusIds {
            not_started: get_status_id_by_name(pool, "Not Started").await?,
            waiting: get_status_id_by_name(pool, "Waiting").await?,
            in_progress: get_status_id_by_name(pool, "In Progress").await?,
            completed: get_status_id_by_name(pool, "Completed").await?,
        });
    }
}

pub async fn get_status(pool: &sqlx::MySqlPool, id: i32) -> Result<Status, sqlx::Error> {
    let status = query_as!(
        Status,
        "SELECT s.id, s.name FROM statuses s WHERE s.id = ?",
        id
    )
    .fetch_one(pool)
    .await?;
    return Ok(status);
}

pub async fn get_statuses(pool: &sqlx::MySqlPool) -> Result<Vec<Status>, sqlx::Error> {
    let users = query_as!(Status, "SELECT s.id, s.name FROM statuses s",)
        .fetch_all(pool)
        .await?;

    return Ok(users);
}

pub async fn update_status(pool: &sqlx::MySqlPool, id: i32, name: &str) -> Result<(), sqlx::Error> {
    let result = query!("UPDATE statuses SET name = ? WHERE id = ?", name, id)
        .execute(pool)
        .await?;
    if result.rows_affected() == 0 {
        Err(sqlx::Error::RowNotFound)
    } else {
        Ok(())
    }
}

pub async fn get_status_id_by_name(pool: &sqlx::MySqlPool, name: &str) -> Result<i32, sqlx::Error> {
    let row = query!("SELECT id FROM statuses s WHERE s.name = ?", name)
        .fetch_optional(pool)
        .await?;

    match row {
        Some(r) => Ok(r.id),
        None => Err(sqlx::Error::RowNotFound),
    }
}
