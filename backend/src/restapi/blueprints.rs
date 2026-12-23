use crate::{
    db::{blueprints, permissions::Perm},
    restapi::{
        auth::{self, CurrentUser},
        errors::sqlx_error_to_http,
    },
};
use actix_web::{HttpResponse, Responder, get, web};

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(get_blueprints);
}

#[get("/blueprints")]
async fn get_blueprints(
    pool: web::Data<sqlx::MySqlPool>,
    user: Option<CurrentUser>,
) -> impl Responder {
    if let Err(resp) = auth::require(&user, Perm::PartsRead) {
        return resp;
    }
    match blueprints::get_blueprints(&pool).await {
        Ok(d) => HttpResponse::Ok().json(d),
        Err(e) => sqlx_error_to_http(e),
    }
}
