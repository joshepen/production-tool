use crate::db::permissions::{self, NewGrant, Perm};
use crate::restapi::auth::CurrentUser;
use crate::restapi::errors::{change_error_to_http, sqlx_error_to_http};
use actix_web::{HttpResponse, Responder, delete, get, post, web};

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(get_me);
    cfg.service(get_permissions);
    cfg.service(post_grant);
    cfg.service(delete_grant);
}

/// The selected user and their effective permissions.
#[get("/me")]
async fn get_me(user: CurrentUser) -> impl Responder {
    HttpResponse::Ok().json(user)
}

#[get("/permissions")]
async fn get_permissions(pool: web::Data<sqlx::MySqlPool>, user: CurrentUser) -> impl Responder {
    if let Err(r) = user.require(Perm::PermissionsManage) {
        return r;
    }
    match permissions::get_permissions(&pool).await {
        Ok(p) => HttpResponse::Ok().json(p),
        Err(e) => sqlx_error_to_http(e),
    }
}

#[post("/permission/{id}/grant")]
async fn post_grant(
    pool: web::Data<sqlx::MySqlPool>,
    user: CurrentUser,
    id: web::Path<i32>,
    body: web::Json<NewGrant>,
) -> impl Responder {
    if let Err(r) = user.require(Perm::PermissionsManage) {
        return r;
    }
    match permissions::grant(&pool, *id, body.principal_id).await {
        Ok(_) => HttpResponse::Ok().finish(),
        Err(e) => sqlx_error_to_http(e),
    }
}

#[delete("/permission/{id}/grant/{principal_id}")]
async fn delete_grant(
    pool: web::Data<sqlx::MySqlPool>,
    user: CurrentUser,
    path: web::Path<(i32, i32)>,
) -> impl Responder {
    if let Err(r) = user.require(Perm::PermissionsManage) {
        return r;
    }
    let (id, principal_id) = *path;
    match permissions::revoke(&pool, id, principal_id).await {
        Ok(_) => HttpResponse::Ok().finish(),
        Err(e) => change_error_to_http(e),
    }
}
