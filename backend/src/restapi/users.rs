use crate::db::permissions::Perm;
use crate::db::users;
use crate::restapi::auth::{self, CurrentUser};
use crate::restapi::errors::{change_error_to_http, sqlx_error_to_http};
use actix_web::{HttpResponse, Responder, delete, get, post, put, web};

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(get_user);
    cfg.service(delete_user);
    cfg.service(get_users);
    cfg.service(get_pretty_users);
    cfg.service(post_user);
    cfg.service(put_user);
}

/// Ids and names only, open to everyone: the user selector needs it before anyone is
/// selected. Everything else here needs hr.read, and changes need hr.write.
#[get("/users")]
async fn get_users(pool: web::Data<sqlx::MySqlPool>) -> impl Responder {
    match users::get_users(&pool).await {
        Ok(user) => HttpResponse::Ok().json(user),
        Err(e) => sqlx_error_to_http(e),
    }
}

#[get("/pretty_users")]
async fn get_pretty_users(
    pool: web::Data<sqlx::MySqlPool>,
    user: Option<CurrentUser>,
) -> impl Responder {
    if let Err(resp) = auth::require(&user, Perm::HrRead) {
        return resp;
    }
    match users::get_pretty_users(&pool).await {
        Ok(user) => HttpResponse::Ok().json(user),
        Err(e) => sqlx_error_to_http(e),
    }
}

#[get("/user/{id}")]
async fn get_user(
    pool: web::Data<sqlx::MySqlPool>,
    user: Option<CurrentUser>,
    id: web::Path<i32>,
) -> impl Responder {
    if let Err(resp) = auth::require(&user, Perm::HrRead) {
        return resp;
    }
    match users::get_user(&pool, *id).await {
        Ok(user) => HttpResponse::Ok().json(user),
        Err(e) => sqlx_error_to_http(e),
    }
}

#[delete("/user/{id}")]
async fn delete_user(
    pool: web::Data<sqlx::MySqlPool>,
    user: Option<CurrentUser>,
    id: web::Path<i32>,
) -> impl Responder {
    if let Err(resp) = auth::require(&user, Perm::HrWrite) {
        return resp;
    }
    match users::delete_user(&pool, *id).await {
        Ok(_) => HttpResponse::Ok().finish(),
        Err(e) => change_error_to_http(e),
    }
}

#[post("/user")]
async fn post_user(
    pool: web::Data<sqlx::MySqlPool>,
    user: Option<CurrentUser>,
    body: web::Json<users::NewUser>,
) -> impl Responder {
    if let Err(resp) = auth::require(&user, Perm::HrWrite) {
        return resp;
    }
    match users::create_user(&pool, &body).await {
        Ok(id) => HttpResponse::Ok().body(id.to_string()),
        Err(e) => sqlx_error_to_http(e),
    }
}

#[put("/user/{id}")]
async fn put_user(
    pool: web::Data<sqlx::MySqlPool>,
    id: web::Path<i32>,
    user: Option<CurrentUser>,
    body: web::Json<users::NewUser>,
) -> impl Responder {
    if let Err(resp) = auth::require(&user, Perm::HrWrite) {
        return resp;
    }
    match users::update_user(&pool, *id, &body).await {
        Ok(_) => HttpResponse::Ok().finish(),
        Err(e) => sqlx_error_to_http(e),
    }
}
