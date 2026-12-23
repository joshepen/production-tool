pub mod blueprints;
pub mod groups;
pub mod inventory;
pub mod operations;
pub mod parts;
pub mod permissions;
pub mod product_orders;
pub mod statuses;
pub mod users;
pub mod work_centers;
pub mod work_orders;

/// A write that was refused because it would break a rule (sent as 409 with the
/// message), or that failed in the database.
pub enum ChangeError {
    Conflict(&'static str),
    Db(sqlx::Error),
}

impl From<sqlx::Error> for ChangeError {
    fn from(e: sqlx::Error) -> Self {
        ChangeError::Db(e)
    }
}
