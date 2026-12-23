use crate::{
    db::{parts, permissions::Perm},
    restapi::{
        auth::{self, CurrentUser},
        errors::{change_error_to_http, sqlx_error_to_http},
    },
};
use actix_web::{HttpResponse, Responder, delete, get, post, put, web};

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(get_parts);
    cfg.service(get_part);
    cfg.service(get_pretty_parts);
    cfg.service(delete_part);
    cfg.service(post_part);
    cfg.service(put_part);
}

/// Names and the final-product flag only; open to everyone, for pickers.
#[get("/parts")]
async fn get_parts(pool: web::Data<sqlx::MySqlPool>) -> impl Responder {
    match parts::get_parts(&pool).await {
        Ok(d) => HttpResponse::Ok().json(d),
        Err(e) => sqlx_error_to_http(e),
    }
}

#[get("/pretty_parts")]
async fn get_pretty_parts(
    pool: web::Data<sqlx::MySqlPool>,
    user: Option<CurrentUser>,
) -> impl Responder {
    if let Err(resp) = auth::require(&user, Perm::PartsRead) {
        return resp;
    }
    match parts::get_pretty_parts(&pool).await {
        Ok(d) => HttpResponse::Ok().json(d),
        Err(e) => sqlx_error_to_http(e),
    }
}

#[get("/part/{id}")]
async fn get_part(
    pool: web::Data<sqlx::MySqlPool>,
    user: Option<CurrentUser>,
    id: web::Path<i32>,
) -> impl Responder {
    if let Err(resp) = auth::require(&user, Perm::PartsRead) {
        return resp;
    }
    match parts::get_part(&pool, *id).await {
        Ok(p) => HttpResponse::Ok().json(p),
        Err(e) => sqlx_error_to_http(e),
    }
}

#[delete("/part/{id}")]
async fn delete_part(
    pool: web::Data<sqlx::MySqlPool>,
    user: Option<CurrentUser>,
    id: web::Path<i32>,
) -> impl Responder {
    if let Err(resp) = auth::require(&user, Perm::PartsWrite) {
        return resp;
    }
    match parts::delete_part(&pool, *id).await {
        Ok(_) => HttpResponse::Ok().finish(),
        Err(e) => change_error_to_http(e),
    }
}

#[post("/part")]
async fn post_part(
    pool: web::Data<sqlx::MySqlPool>,
    user: Option<CurrentUser>,
    body: web::Json<parts::NewPart>,
) -> impl Responder {
    if let Err(resp) = auth::require(&user, Perm::PartsWrite) {
        return resp;
    }
    match parts::create_part(&pool, &body).await {
        Ok(id) => HttpResponse::Ok().body(id.to_string()),
        Err(e) => change_error_to_http(e),
    }
}

#[put("/part/{id}")]
async fn put_part(
    pool: web::Data<sqlx::MySqlPool>,
    user: Option<CurrentUser>,
    id: web::Path<i32>,
    body: web::Json<parts::NewPart>,
) -> impl Responder {
    if let Err(resp) = auth::require(&user, Perm::PartsWrite) {
        return resp;
    }
    match parts::update_part(&pool, *id, &body).await {
        Ok(_) => HttpResponse::Ok().finish(),
        Err(e) => change_error_to_http(e),
    }
}
