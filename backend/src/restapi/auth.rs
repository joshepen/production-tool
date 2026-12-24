use crate::db::permissions::{self, Perm};
use crate::restapi::errors::sqlx_error_to_http;
use actix_web::error::InternalError;
use actix_web::{FromRequest, HttpRequest, HttpResponse, dev::Payload, web};
use serde::Serialize;
use std::future::Future;
use std::pin::Pin;

/// The header the frontend sends with the selected user's id. This is a stand-in for real
/// authentication: anyone can claim any user.
pub const USER_HEADER: &str = "X-User-Id";

/// The user making the request, with every permission they hold. Extracting it fails
/// with 401 when the header is missing, malformed or names no user. Take
/// `Option<CurrentUser>` in handlers that also serve anonymous requests.
#[derive(Serialize)]
pub struct CurrentUser {
    pub id: i32,
    pub first_name: String,
    pub last_name: String,
    pub permissions: Vec<String>,
}

impl CurrentUser {
    pub fn has(&self, perm: Perm) -> bool {
        self.permissions.iter().any(|p| p == perm.name())
    }

    /// 403 unless the user holds `perm`.
    pub fn require(&self, perm: Perm) -> Result<(), HttpResponse> {
        if self.has(perm) {
            return Ok(());
        }
        return Err(HttpResponse::Forbidden().body(format!("Requires permission {}", perm.name())));
    }
}

/// 401 without a user, 403 if the user lacks `perm`.
pub fn require(user: &Option<CurrentUser>, perm: Perm) -> Result<(), HttpResponse> {
    match user {
        Some(u) => u.require(perm),
        None => Err(unauthorized()),
    }
}

fn unauthorized() -> HttpResponse {
    HttpResponse::Unauthorized().body(format!("Select a user (missing or unknown {USER_HEADER})"))
}

fn reject(resp: HttpResponse) -> actix_web::Error {
    InternalError::from_response("", resp).into()
}

impl FromRequest for CurrentUser {
    type Error = actix_web::Error;
    type Future = Pin<Box<dyn Future<Output = Result<Self, Self::Error>>>>;

    fn from_request(req: &HttpRequest, _: &mut Payload) -> Self::Future {
        let pool = req.app_data::<web::Data<sqlx::MySqlPool>>().cloned();
        let id = req
            .headers()
            .get(USER_HEADER)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.trim().parse::<i32>().ok());

        Box::pin(async move {
            let (Some(pool), Some(id)) = (pool, id) else {
                return Err(reject(unauthorized()));
            };
            match permissions::load_user(&pool, id).await {
                Ok((u, perms)) => Ok(CurrentUser {
                    id: u.id,
                    first_name: u.first_name,
                    last_name: u.last_name,
                    permissions: permissions::with_implied(perms),
                }),
                Err(sqlx::Error::RowNotFound) => Err(reject(unauthorized())),
                Err(e) => Err(reject(sqlx_error_to_http(e))),
            }
        })
    }
}
