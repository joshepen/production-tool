use crate::db::ChangeError;
use crate::db::permissions::{ADMIN_GROUP_ID, ensure_admin_has_user, lock_memberships};
use sqlx::{query, query_as};

#[derive(serde::Deserialize)]
pub struct NewGroup {
    pub name: String,
}

/// One group-in-group membership (parent `group_id` contains child group `member_id`).
#[derive(serde::Serialize)]
pub struct GroupEdge {
    pub group_id: i32,
    pub member_id: i32,
}

#[derive(serde::Serialize)]
pub struct Group {
    pub id: i32,
    pub name: String,
}

/// A group as listed by `GET /pretty_groups`, with its number of direct members.
#[derive(serde::Serialize)]
pub struct GroupSummary {
    pub id: i32,
    pub name: String,
    pub member_count: i64,
}

#[derive(serde::Deserialize)]
pub struct NewMembership {
    pub member_id: i32,
}

#[derive(serde::Serialize)]
pub struct Member {
    pub id: i32,
    /// "user" or "group"
    pub kind: String,
    pub name: String,
}

/// A member reached directly or through nested groups.
#[derive(serde::Serialize)]
pub struct EffectiveMember {
    pub id: i32,
    /// "user" or "group"
    pub kind: String,
    pub name: String,
    /// Whether the queried group contains this member directly.
    pub direct: bool,
    /// Names of the nested groups that contain this member, comma separated.
    pub via: Option<String>,
}

/// Ids and names only, for pickers anyone can use.
pub async fn get_groups(pool: &sqlx::MySqlPool) -> Result<Vec<Group>, sqlx::Error> {
    let groups = query_as!(Group, "SELECT id, name FROM user_groups ORDER BY id")
        .fetch_all(pool)
        .await?;
    return Ok(groups);
}

pub async fn get_pretty_groups(pool: &sqlx::MySqlPool) -> Result<Vec<GroupSummary>, sqlx::Error> {
    let groups = query_as!(
        GroupSummary,
        r#"SELECT g.id, g.name, COUNT(gm.member_id) AS `member_count!: i64`
           FROM user_groups g
           LEFT JOIN group_memberships gm ON gm.group_id = g.id
           GROUP BY g.id, g.name
           ORDER BY g.id"#
    )
    .fetch_all(pool)
    .await?;
    return Ok(groups);
}

/// Every group-to-group membership, for building the group hierarchy client-side.
pub async fn get_group_edges(pool: &sqlx::MySqlPool) -> Result<Vec<GroupEdge>, sqlx::Error> {
    let edges = query_as!(
        GroupEdge,
        r#"SELECT gm.group_id, gm.member_id
           FROM group_memberships gm
           JOIN user_groups g ON g.id = gm.member_id
           ORDER BY gm.group_id, gm.member_id"#
    )
    .fetch_all(pool)
    .await?;
    return Ok(edges);
}

pub async fn get_group(pool: &sqlx::MySqlPool, id: i32) -> Result<Group, sqlx::Error> {
    let group = query_as!(
        Group,
        "SELECT g.id, g.name FROM user_groups g WHERE g.id = ?",
        id
    )
    .fetch_one(pool)
    .await?;
    return Ok(group);
}

pub async fn create_group(pool: &sqlx::MySqlPool, g: &NewGroup) -> Result<u64, sqlx::Error> {
    let mut conn = pool.begin().await?;

    let id = query!("INSERT INTO principals () VALUES ()")
        .execute(&mut *conn)
        .await?
        .last_insert_id();

    query!(
        "INSERT INTO user_groups (id, name) VALUES (?, ?)",
        id,
        g.name
    )
    .execute(&mut *conn)
    .await?;

    conn.commit().await?;
    return Ok(id);
}

pub async fn update_group(pool: &sqlx::MySqlPool, id: i32, name: &str) -> Result<(), sqlx::Error> {
    let result = query!("UPDATE user_groups SET name = ? WHERE id = ?", name, id)
        .execute(pool)
        .await?;
    // MySQL reports 0 affected rows when the name is unchanged, so check existence separately.
    if result.rows_affected() == 0 {
        get_group(pool, id).await?;
    }
    return Ok(());
}

/// Deletes the group, its memberships (both as parent and as member), its permission
/// grants and its principal row. The Admin group cannot be deleted, nor a group whose
/// removal would leave Admin without a user.
pub async fn delete_group(pool: &sqlx::MySqlPool, id: i32) -> Result<(), ChangeError> {
    if id == ADMIN_GROUP_ID {
        return Err(ChangeError::Conflict("The Admin group cannot be deleted"));
    }

    let mut conn = pool.begin().await?;
    lock_memberships(&mut conn).await?;

    query!("DELETE FROM permission_grants WHERE principal_id = ?", id)
        .execute(&mut *conn)
        .await?;

    query!(
        "DELETE FROM group_memberships WHERE group_id = ? OR member_id = ?",
        id,
        id
    )
    .execute(&mut *conn)
    .await?;

    let result = query!("DELETE FROM user_groups WHERE id = ?", id)
        .execute(&mut *conn)
        .await?;
    if result.rows_affected() == 0 {
        return Err(sqlx::Error::RowNotFound.into());
    }

    query!("DELETE FROM principals WHERE id = ?", id)
        .execute(&mut *conn)
        .await?;

    ensure_admin_has_user(&mut conn).await?;
    conn.commit().await?;
    return Ok(());
}

/// Direct members (users and groups) of a group.
pub async fn get_members(
    pool: &sqlx::MySqlPool,
    group_id: i32,
) -> Result<Vec<Member>, sqlx::Error> {
    // 404 for an unknown group rather than an empty list
    get_group(pool, group_id).await?;

    let members = query_as!(
        Member,
        r#"SELECT gm.member_id AS id,
             (CASE WHEN u.id IS NOT NULL THEN 'user' ELSE 'group' END) AS `kind!: String`,
             COALESCE(CONCAT(u.first_name, ' ', u.last_name), g.name) AS `name!: String`
           FROM group_memberships gm
           LEFT JOIN users u ON u.id = gm.member_id
           LEFT JOIN user_groups g ON g.id = gm.member_id
           WHERE gm.group_id = ?
           ORDER BY gm.member_id"#,
        group_id
    )
    .fetch_all(pool)
    .await?;
    return Ok(members);
}

/// Every member of a group, directly or through nested groups, each listed once.
pub async fn get_effective_members(
    pool: &sqlx::MySqlPool,
    group_id: i32,
) -> Result<Vec<EffectiveMember>, sqlx::Error> {
    get_group(pool, group_id).await?;

    let members = query_as!(
        EffectiveMember,
        r#"WITH RECURSIVE subtree (id) AS (
             SELECT CAST(? AS SIGNED)
             UNION
             SELECT gm.member_id FROM group_memberships gm
             JOIN subtree s ON gm.group_id = s.id
           )
           SELECT gm.member_id AS id,
             (CASE WHEN u.id IS NOT NULL THEN 'user' ELSE 'group' END) AS `kind!: String`,
             COALESCE(CONCAT(u.first_name, ' ', u.last_name), g.name) AS `name!: String`,
             MAX(gm.group_id = ?) AS `direct!: bool`,
             GROUP_CONCAT(DISTINCT IF(gm.group_id = ?, NULL, pg.name)
                          ORDER BY pg.name SEPARATOR ', ') AS `via: String`
           FROM group_memberships gm
           JOIN subtree s ON s.id = gm.group_id
           JOIN user_groups pg ON pg.id = gm.group_id
           LEFT JOIN users u ON u.id = gm.member_id
           LEFT JOIN user_groups g ON g.id = gm.member_id
           GROUP BY gm.member_id, u.id, u.first_name, u.last_name, g.name
           ORDER BY gm.member_id"#,
        group_id,
        group_id,
        group_id
    )
    .fetch_all(pool)
    .await?;
    return Ok(members);
}

/// Adds `member_id` (a user or a group) to `group_id`, refusing any membership that would
/// create a cycle, including a group containing itself.
pub async fn add_member(
    pool: &sqlx::MySqlPool,
    group_id: i32,
    member_id: i32,
) -> Result<(), ChangeError> {
    let mut conn = pool.begin().await?;

    // Serialize membership changes: without this, two concurrent inserts (A in B, B in A)
    // could each pass the cycle check before the other commits. Locking every group row
    // also makes the snapshot read below see all committed memberships.
    lock_memberships(&mut conn).await?;

    // A cycle forms iff group_id is already reachable from member_id (or is member_id).
    let would_cycle = query!(
        r#"WITH RECURSIVE descendants (id) AS (
             SELECT CAST(? AS SIGNED)
             UNION
             SELECT gm.member_id FROM group_memberships gm
             JOIN descendants d ON gm.group_id = d.id
           )
           SELECT EXISTS(SELECT 1 FROM descendants WHERE id = ?) AS `found!: bool`"#,
        member_id,
        group_id
    )
    .fetch_one(&mut *conn)
    .await?
    .found;

    if would_cycle {
        return Err(ChangeError::Conflict(
            "A group cannot contain itself, directly or through nested groups",
        ));
    }

    query!(
        "INSERT INTO group_memberships (group_id, member_id) VALUES (?, ?)",
        group_id,
        member_id
    )
    .execute(&mut *conn)
    .await?;

    conn.commit().await?;
    return Ok(());
}

/// Removes a direct membership, refusing to leave the Admin group without a user.
pub async fn remove_member(
    pool: &sqlx::MySqlPool,
    group_id: i32,
    member_id: i32,
) -> Result<(), ChangeError> {
    let mut conn = pool.begin().await?;
    lock_memberships(&mut conn).await?;

    let result = query!(
        "DELETE FROM group_memberships WHERE group_id = ? AND member_id = ?",
        group_id,
        member_id
    )
    .execute(&mut *conn)
    .await?;
    if result.rows_affected() == 0 {
        return Err(sqlx::Error::RowNotFound.into());
    }

    ensure_admin_has_user(&mut conn).await?;
    conn.commit().await?;
    return Ok(());
}

/// Groups a principal (user or group) is directly a member of.
pub async fn get_groups_of(
    pool: &sqlx::MySqlPool,
    principal_id: i32,
) -> Result<Vec<Group>, sqlx::Error> {
    let groups = query_as!(
        Group,
        "SELECT g.id, g.name FROM group_memberships gm
         JOIN user_groups g ON g.id = gm.group_id
         WHERE gm.member_id = ?
         ORDER BY g.id",
        principal_id
    )
    .fetch_all(pool)
    .await?;
    return Ok(groups);
}

/// Every group a principal belongs to, directly or through nested groups.
pub async fn get_effective_groups_of(
    pool: &sqlx::MySqlPool,
    principal_id: i32,
) -> Result<Vec<Group>, sqlx::Error> {
    let groups = query_as!(
        Group,
        r#"WITH RECURSIVE ancestors (id) AS (
             SELECT gm.group_id FROM group_memberships gm WHERE gm.member_id = ?
             UNION
             SELECT gm.group_id FROM group_memberships gm
             JOIN ancestors a ON gm.member_id = a.id
           )
           SELECT g.id AS `id!`, g.name AS `name!` FROM ancestors a
           JOIN user_groups g ON g.id = a.id
           ORDER BY g.id"#,
        principal_id
    )
    .fetch_all(pool)
    .await?;
    return Ok(groups);
}
