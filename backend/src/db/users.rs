use chrono::{self, DateTime, Utc};
use serde;
use sqlx::{query, query_as};

#[derive(serde::Deserialize)]
pub struct NewUser {
    pub first_name: String,
    pub last_name: String,
    pub hired_at: Option<DateTime<Utc>>,
}

#[derive(serde::Serialize)]
pub struct User {
    pub id: i32,
    pub first_name: String,
    pub last_name: String,
    pub hired_at: DateTime<Utc>,
}

#[derive(serde::Serialize)]
pub struct PrettyUser {
    pub id: i32,
    pub first_name: String,
    pub last_name: String,
    pub hired_at: DateTime<Utc>,
    /// Comma-separated names of the groups the user is directly in.
    pub groups: String,
}

pub async fn get_user(pool: &sqlx::MySqlPool, id: i32) -> Result<User, sqlx::Error> {
    let user = query_as!(
        User,
        "SELECT u.id, u.first_name, u.last_name, u.hired_at FROM users u WHERE u.id = ?",
        id
    )
    .fetch_one(pool)
    .await?;
    return Ok(user);
}

pub async fn get_users(pool: &sqlx::MySqlPool) -> Result<Vec<User>, sqlx::Error> {
    let users = query_as!(
        User,
        "SELECT u.id, u.first_name, u.last_name, u.hired_at FROM users u"
    )
    .fetch_all(pool)
    .await?;

    return Ok(users);
}

pub async fn get_pretty_users(pool: &sqlx::MySqlPool) -> Result<Vec<PrettyUser>, sqlx::Error> {
    let users = query_as!(
        PrettyUser,
        r#"SELECT u.id, u.first_name, u.last_name, u.hired_at,
             COALESCE(GROUP_CONCAT(g.name ORDER BY g.name SEPARATOR ', '), '') AS `groups!: String`
           FROM users u
           LEFT JOIN group_memberships gm ON gm.member_id = u.id
           LEFT JOIN user_groups g ON g.id = gm.group_id
           GROUP BY u.id, u.first_name, u.last_name, u.hired_at
           ORDER BY u.id"#
    )
    .fetch_all(pool)
    .await?;

    return Ok(users);
}

pub async fn create_user(pool: &sqlx::MySqlPool, u: &NewUser) -> Result<u64, sqlx::Error> {
    let mut conn = pool.begin().await?;

    // users.id is a FK to principals.id, which owns the id sequence shared with groups.
    let id = query!("INSERT INTO principals () VALUES ()")
        .execute(&mut *conn)
        .await?
        .last_insert_id();

    match u.hired_at {
        Some(h) => query!(
            "INSERT INTO users (id, first_name, last_name, hired_at) VALUES (?, ?, ?, ?)",
            id,
            u.first_name,
            u.last_name,
            h
        ),
        None => query!(
            "INSERT INTO users (id, first_name, last_name) VALUES (?, ?, ?)",
            id,
            u.first_name,
            u.last_name,
        ),
    }
    .execute(&mut *conn)
    .await?;

    conn.commit().await?;
    return Ok(id);
}

/// Deletes the user, their group memberships and their principal row.
pub async fn delete_user(pool: &sqlx::MySqlPool, id: i32) -> Result<(), sqlx::Error> {
    let mut conn = pool.begin().await?;

    query!("DELETE FROM group_memberships WHERE member_id = ?", id)
        .execute(&mut *conn)
        .await?;

    let result = query!("DELETE FROM users WHERE id = ?", id)
        .execute(&mut *conn)
        .await?;
    if result.rows_affected() == 0 {
        return Err(sqlx::Error::RowNotFound);
    }

    query!("DELETE FROM principals WHERE id = ?", id)
        .execute(&mut *conn)
        .await?;

    conn.commit().await?;
    return Ok(());
}

pub async fn update_user(pool: &sqlx::MySqlPool, id: i32, u: &NewUser) -> Result<(), sqlx::Error> {
    let result = match u.hired_at {
        Some(h) => query!(
            "UPDATE users SET first_name = ?, last_name = ?, hired_at = ? WHERE id = ?",
            u.first_name,
            u.last_name,
            h,
            id
        ),
        None => query!(
            "UPDATE users SET first_name = ?, last_name = ? WHERE id = ?",
            u.first_name,
            u.last_name,
            id
        ),
    }
    .execute(pool)
    .await?;
    // MySQL reports 0 affected rows when nothing changed, so check existence separately.
    if result.rows_affected() == 0 {
        get_user(pool, id).await?;
    }
    Ok(())
}
