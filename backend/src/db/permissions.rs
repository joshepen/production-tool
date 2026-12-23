use super::ChangeError;
use serde::{Deserialize, Serialize};
use sqlx::{MySqlConnection, query, query_as};

/// The seeded Admin group. It always holds `permissions.manage` and always contains at
/// least one user, so nobody can lock everyone out of managing permissions.
pub const ADMIN_GROUP_ID: i32 = 1;

/// Every permission the backend checks. This is the only list: at startup
/// `sync_permissions` makes the `permissions` table match it, so to add a permission add a
/// variant here, list it in `ALL`, and give it a name and description.
#[derive(Clone, Copy, Debug)]
pub enum Perm {
    /// Grant and revoke permissions, and change membership of groups that hold any.
    PermissionsManage,
    /// See users and their HR details (hire date, groups).
    HrRead,
    /// Create, edit and delete users. Implies `HrRead`.
    HrWrite,
    /// See inventory items and their quantities.
    InventoryRead,
    /// Create, edit and delete inventory items. Implies `InventoryRead`.
    InventoryWrite,
    /// See the parts list and blueprints. Part names alone are open to everyone, for pickers.
    PartsRead,
    /// Create, edit and delete parts and their blueprints. Implies `PartsRead`.
    PartsWrite,
    /// See work orders (with their operations), work centers and product orders. Work center
    /// and status names alone are open to everyone.
    OperationsRead,
    /// Create, edit and delete work orders, work centers and product orders, and start,
    /// complete and assign operations. Implies `OperationsRead`.
    OperationsWrite,
}

impl Perm {
    pub const ALL: &'static [Perm] = &[
        Perm::PermissionsManage,
        Perm::HrRead,
        Perm::HrWrite,
        Perm::InventoryRead,
        Perm::InventoryWrite,
        Perm::PartsRead,
        Perm::PartsWrite,
        Perm::OperationsRead,
        Perm::OperationsWrite,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Perm::PermissionsManage => "permissions.manage",
            Perm::HrRead => "hr.read",
            Perm::HrWrite => "hr.write",
            Perm::InventoryRead => "inventory.read",
            Perm::InventoryWrite => "inventory.write",
            Perm::PartsRead => "parts.read",
            Perm::PartsWrite => "parts.write",
            Perm::OperationsRead => "operations.read",
            Perm::OperationsWrite => "operations.write",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Perm::PermissionsManage => {
                "View, grant and revoke permissions, and change membership of groups that hold permissions"
            }
            Perm::HrRead => "View users and their HR details",
            Perm::HrWrite => "Create, edit and delete users (includes hr.read)",
            Perm::InventoryRead => "View inventory items",
            Perm::InventoryWrite => {
                "Create, edit and delete inventory items (includes inventory.read)"
            }
            Perm::PartsRead => "View parts and their blueprints",
            Perm::PartsWrite => {
                "Create, edit and delete parts and their blueprints (includes parts.read)"
            }
            Perm::OperationsRead => "View work orders, work centers and product orders",
            Perm::OperationsWrite => {
                "Create, edit and delete work orders, work centers and product orders, and work on operations (includes operations.read)"
            }
        }
    }

    /// Permissions that holding `self` also gives, e.g. write implies read.
    pub fn implies(self) -> &'static [Perm] {
        match self {
            Perm::HrWrite => &[Perm::HrRead],
            Perm::InventoryWrite => &[Perm::InventoryRead],
            Perm::PartsWrite => &[Perm::PartsRead],
            Perm::OperationsWrite => &[Perm::OperationsRead],
            Perm::PermissionsManage
            | Perm::HrRead
            | Perm::InventoryRead
            | Perm::PartsRead
            | Perm::OperationsRead => &[],
        }
    }

    pub fn from_name(name: &str) -> Option<Perm> {
        Perm::ALL.iter().copied().find(|p| p.name() == name)
    }
}

/// Add every permission implied by one already in `names`, without duplicates.
pub fn with_implied(mut names: Vec<String>) -> Vec<String> {
    let held: Vec<Perm> = names.iter().filter_map(|n| Perm::from_name(n)).collect();
    for perm in held {
        for implied in perm.implies() {
            if !names.iter().any(|n| n == implied.name()) {
                names.push(implied.name().to_string());
            }
        }
    }
    names.sort();
    return names;
}

/// Make the `permissions` table match `Perm::ALL`: insert missing permissions, update
/// descriptions, and delete permissions (and their grants) that are no longer in the code.
/// Also makes sure the Admin group holds `permissions.manage`.
pub async fn sync_permissions(pool: &sqlx::MySqlPool) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;

    for perm in Perm::ALL {
        query!(
            "INSERT INTO permissions (name, description) VALUES (?, ?)
             ON DUPLICATE KEY UPDATE description = ?",
            perm.name(),
            perm.description(),
            perm.description(),
        )
        .execute(&mut *tx)
        .await?;
    }

    let existing = query!("SELECT id, name FROM permissions")
        .fetch_all(&mut *tx)
        .await?;
    for row in existing {
        if Perm::ALL.iter().any(|p| p.name() == row.name) {
            continue;
        }
        let removed = query!(
            "DELETE FROM permission_grants WHERE permission_id = ?",
            row.id
        )
        .execute(&mut *tx)
        .await?
        .rows_affected();
        query!("DELETE FROM permissions WHERE id = ?", row.id)
            .execute(&mut *tx)
            .await?;
        eprintln!(
            "Removed permission '{}' (no longer in the code) and its {} grant(s)",
            row.name, removed
        );
    }

    query!(
        "INSERT IGNORE INTO permission_grants (permission_id, principal_id)
         SELECT id, ? FROM permissions WHERE name = ?",
        ADMIN_GROUP_ID,
        Perm::PermissionsManage.name(),
    )
    .execute(&mut *tx)
    .await?;

    tx.commit().await
}

#[derive(Serialize)]
pub struct CurrentUserRow {
    pub id: i32,
    pub first_name: String,
    pub last_name: String,
}

#[derive(Serialize)]
pub struct Grant {
    pub principal_id: i32,
    pub kind: String,
    pub name: String,
}

#[derive(Serialize)]
pub struct Permission {
    pub id: i32,
    pub name: String,
    pub description: Option<String>,
    pub grants: Vec<Grant>,
}

#[derive(Deserialize)]
pub struct NewGrant {
    pub principal_id: i32,
}

/// The user with this id and the names of every permission they hold, granted to them
/// directly or to any group they are in, however deeply nested.
pub async fn load_user(
    pool: &sqlx::MySqlPool,
    user_id: i32,
) -> Result<(CurrentUserRow, Vec<String>), sqlx::Error> {
    let user = query_as!(
        CurrentUserRow,
        "SELECT id, first_name, last_name FROM users WHERE id = ?",
        user_id
    )
    .fetch_one(pool)
    .await?;

    let names = query!(
        r#"WITH RECURSIVE ancestors (id) AS (
             SELECT CAST(? AS SIGNED)
             UNION
             SELECT gm.group_id FROM group_memberships gm
             JOIN ancestors a ON gm.member_id = a.id
           )
           SELECT DISTINCT p.name FROM permissions p
           JOIN permission_grants pg ON pg.permission_id = p.id
           JOIN ancestors a ON a.id = pg.principal_id
           ORDER BY p.name"#,
        user_id
    )
    .fetch_all(pool)
    .await?
    .into_iter()
    .map(|r| r.name)
    .collect();

    return Ok((user, names));
}

/// Whether members of this group receive any permission, through a grant to the group
/// itself or to a group that contains it.
pub async fn group_has_grants(pool: &sqlx::MySqlPool, group_id: i32) -> Result<bool, sqlx::Error> {
    let found = query!(
        r#"WITH RECURSIVE ancestors (id) AS (
             SELECT CAST(? AS SIGNED)
             UNION
             SELECT gm.group_id FROM group_memberships gm
             JOIN ancestors a ON gm.member_id = a.id
           )
           SELECT EXISTS(
             SELECT 1 FROM permission_grants pg JOIN ancestors a ON a.id = pg.principal_id
           ) AS `found!: bool`"#,
        group_id
    )
    .fetch_one(pool)
    .await?
    .found;
    return Ok(found);
}

/// Every permission with the users and groups it is granted to directly.
pub async fn get_permissions(pool: &sqlx::MySqlPool) -> Result<Vec<Permission>, sqlx::Error> {
    let mut permissions: Vec<Permission> =
        query!("SELECT id, name, description FROM permissions ORDER BY name")
            .fetch_all(pool)
            .await?
            .into_iter()
            .map(|r| Permission {
                id: r.id,
                name: r.name,
                description: r.description,
                grants: Vec::new(),
            })
            .collect();

    let grants = query!(
        r#"SELECT pg.permission_id, pg.principal_id,
             (CASE WHEN u.id IS NOT NULL THEN 'user' ELSE 'group' END) AS `kind!: String`,
             COALESCE(CONCAT(u.first_name, ' ', u.last_name), g.name) AS `name!: String`
           FROM permission_grants pg
           LEFT JOIN users u ON u.id = pg.principal_id
           LEFT JOIN user_groups g ON g.id = pg.principal_id
           ORDER BY 3, 4"#
    )
    .fetch_all(pool)
    .await?;

    for g in grants {
        if let Some(p) = permissions.iter_mut().find(|p| p.id == g.permission_id) {
            p.grants.push(Grant {
                principal_id: g.principal_id,
                kind: g.kind,
                name: g.name,
            });
        }
    }
    return Ok(permissions);
}

pub async fn grant(
    pool: &sqlx::MySqlPool,
    permission_id: i32,
    principal_id: i32,
) -> Result<(), sqlx::Error> {
    query!(
        "INSERT INTO permission_grants (permission_id, principal_id) VALUES (?, ?)",
        permission_id,
        principal_id
    )
    .execute(pool)
    .await?;
    return Ok(());
}

pub async fn revoke(
    pool: &sqlx::MySqlPool,
    permission_id: i32,
    principal_id: i32,
) -> Result<(), ChangeError> {
    if principal_id == ADMIN_GROUP_ID {
        let name = query!("SELECT name FROM permissions WHERE id = ?", permission_id)
            .fetch_one(pool)
            .await?
            .name;
        if name == Perm::PermissionsManage.name() {
            return Err(ChangeError::Conflict(
                "The Admin group must keep the permission to manage permissions",
            ));
        }
    }

    let result = query!(
        "DELETE FROM permission_grants WHERE permission_id = ? AND principal_id = ?",
        permission_id,
        principal_id
    )
    .execute(pool)
    .await?;
    if result.rows_affected() == 0 {
        return Err(sqlx::Error::RowNotFound.into());
    }
    return Ok(());
}

/// Takes the lock that serializes membership changes. Call it first in the transaction,
/// so later reads see every committed change.
pub async fn lock_memberships(conn: &mut MySqlConnection) -> Result<(), sqlx::Error> {
    query!("SELECT id FROM user_groups FOR UPDATE")
        .fetch_all(conn)
        .await?;
    return Ok(());
}

/// Fails if the Admin group no longer contains a user, directly or through nested groups.
/// Call it after the change, inside the same transaction and after `lock_memberships`.
pub async fn ensure_admin_has_user(conn: &mut MySqlConnection) -> Result<(), ChangeError> {
    let has_user = query!(
        r#"WITH RECURSIVE subtree (id) AS (
             SELECT member_id FROM group_memberships WHERE group_id = ?
             UNION
             SELECT gm.member_id FROM group_memberships gm
             JOIN subtree s ON gm.group_id = s.id
           )
           SELECT EXISTS(SELECT 1 FROM subtree s JOIN users u ON u.id = s.id) AS `found!: bool`"#,
        ADMIN_GROUP_ID
    )
    .fetch_one(conn)
    .await?
    .found;

    if !has_user {
        return Err(ChangeError::Conflict(
            "The Admin group must keep at least one user",
        ));
    }
    return Ok(());
}
