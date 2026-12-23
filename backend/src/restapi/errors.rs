use crate::db::ChangeError;
use actix_web::HttpResponse;
use sqlx::Error as SqlxError;
use sqlx::mysql::MySqlDatabaseError;

pub fn sqlx_error_to_http(err: SqlxError) -> actix_web::HttpResponse {
    match err {
        SqlxError::RowNotFound => HttpResponse::NotFound().body("Resource not found"),

        // `code()` is the SQLSTATE (e.g. 23000 for every integrity error), so match on the
        // MySQL error number to tell those apart.
        SqlxError::Database(db_err) => match db_err
            .try_downcast_ref::<MySqlDatabaseError>()
            .map(|e| e.number())
        {
            Some(1062) => HttpResponse::Conflict().body("Resource already exists"),

            Some(1451) => HttpResponse::BadRequest()
                .body("Dependency restriction: other rows depend on this row."),

            Some(1452) => HttpResponse::BadRequest().body("Invalid foreign key reference"),

            Some(3819) => HttpResponse::BadRequest().body("Check constraint violated"),

            _ if db_err.code().as_deref() == Some("23000") => {
                HttpResponse::BadRequest().body("Integrity constraint violated")
            }

            _ => HttpResponse::InternalServerError().body("Database error"),
        },

        SqlxError::PoolTimedOut | SqlxError::PoolClosed | SqlxError::Io(_) => {
            HttpResponse::ServiceUnavailable().body("Database unavailable")
        }

        _ => HttpResponse::InternalServerError().body("Internal server error"),
    }
}

pub fn change_error_to_http(err: ChangeError) -> HttpResponse {
    match err {
        ChangeError::Conflict(msg) => HttpResponse::Conflict().body(msg),
        ChangeError::Db(e) => sqlx_error_to_http(e),
    }
}
