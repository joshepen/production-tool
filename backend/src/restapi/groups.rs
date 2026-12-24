use crate::db::groups;
use crate::db::permissions::{self, Perm};
use crate::restapi::auth::{self, CurrentUser};
use crate::restapi::errors::{change_error_to_http, sqlx_error_to_http};
use actix_web::{HttpResponse, Responder, delete, get, post, put, web};

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(get_groups);
    cfg.service(get_pretty_groups);
    cfg.service(get_group_edges);
    cfg.service(get_group);
    cfg.service(delete_group);
    cfg.service(post_group);
    cfg.service(put_group);
    cfg.service(get_members);
    cfg.service(get_effective_members);
    cfg.service(post_member);
    cfg.service(delete_member);
    cfg.service(get_groups_of);
    cfg.service(get_effective_groups_of);
}

/// Ids and names only, open to everyone: feeds group pickers (permissions, user dialogs).
#[get("/groups")]
async fn get_groups(pool: web::Data<sqlx::MySqlPool>) -> impl Responder {
    match groups::get_groups(&pool).await {
        Ok(g) => HttpResponse::Ok().json(g),
        Err(e) => sqlx_error_to_http(e),
    }
}

#[get("/pretty_groups")]
async fn get_pretty_groups(
    pool: web::Data<sqlx::MySqlPool>,
    user: Option<CurrentUser>,
) -> impl Responder {
    if let Err(r) = auth::require(&user, Perm::HrRead) {
        return r;
    }
    match groups::get_pretty_groups(&pool).await {
        Ok(g) => HttpResponse::Ok().json(g),
        Err(e) => sqlx_error_to_http(e),
    }
}

#[get("/group_edges")]
async fn get_group_edges(
    pool: web::Data<sqlx::MySqlPool>,
    user: Option<CurrentUser>,
) -> impl Responder {
    if let Err(r) = auth::require(&user, Perm::HrRead) {
        return r;
    }
    match groups::get_group_edges(&pool).await {
        Ok(e) => HttpResponse::Ok().json(e),
        Err(e) => sqlx_error_to_http(e),
    }
}

#[get("/group/{id}")]
async fn get_group(
    pool: web::Data<sqlx::MySqlPool>,
    user: Option<CurrentUser>,
    id: web::Path<i32>,
) -> impl Responder {
    if let Err(r) = auth::require(&user, Perm::HrRead) {
        return r;
    }
    match groups::get_group(&pool, *id).await {
        Ok(g) => HttpResponse::Ok().json(g),
        Err(e) => sqlx_error_to_http(e),
    }
}

/// Changing who is in a group that carries permissions changes who holds them, so on
/// top of `hr.write` it needs `permissions.manage`.
async fn require_manage_if_privileged(
    pool: &sqlx::MySqlPool,
    user: &Option<CurrentUser>,
    group_id: i32,
) -> Result<(), HttpResponse> {
    match permissions::group_has_grants(pool, group_id).await {
        Ok(true) => auth::require(user, Perm::PermissionsManage),
        Ok(false) => Ok(()),
        Err(e) => Err(sqlx_error_to_http(e)),
    }
}

#[delete("/group/{id}")]
async fn delete_group(
    pool: web::Data<sqlx::MySqlPool>,
    user: Option<CurrentUser>,
    id: web::Path<i32>,
) -> impl Responder {
    if let Err(r) = auth::require(&user, Perm::HrWrite) {
        return r;
    }
    if let Err(r) = require_manage_if_privileged(&pool, &user, *id).await {
        return r;
    }
    match groups::delete_group(&pool, *id).await {
        Ok(_) => HttpResponse::Ok().finish(),
        Err(e) => change_error_to_http(e),
    }
}

#[post("/group")]
async fn post_group(
    pool: web::Data<sqlx::MySqlPool>,
    user: Option<CurrentUser>,
    body: web::Json<groups::NewGroup>,
) -> impl Responder {
    if let Err(r) = auth::require(&user, Perm::HrWrite) {
        return r;
    }
    match groups::create_group(&pool, &body).await {
        Ok(id) => HttpResponse::Ok().body(id.to_string()),
        Err(e) => sqlx_error_to_http(e),
    }
}

#[put("/group/{id}")]
async fn put_group(
    pool: web::Data<sqlx::MySqlPool>,
    user: Option<CurrentUser>,
    id: web::Path<i32>,
    body: web::Json<groups::NewGroup>,
) -> impl Responder {
    if let Err(r) = auth::require(&user, Perm::HrWrite) {
        return r;
    }
    match groups::update_group(&pool, *id, &body.name).await {
        Ok(g) => HttpResponse::Ok().json(g),
        Err(e) => sqlx_error_to_http(e),
    }
}

#[get("/group/{id}/members")]
async fn get_members(
    pool: web::Data<sqlx::MySqlPool>,
    user: Option<CurrentUser>,
    id: web::Path<i32>,
) -> impl Responder {
    if let Err(r) = auth::require(&user, Perm::HrRead) {
        return r;
    }
    match groups::get_members(&pool, *id).await {
        Ok(m) => HttpResponse::Ok().json(m),
        Err(e) => sqlx_error_to_http(e),
    }
}

#[get("/group/{id}/effective_members")]
async fn get_effective_members(
    pool: web::Data<sqlx::MySqlPool>,
    user: Option<CurrentUser>,
    id: web::Path<i32>,
) -> impl Responder {
    if let Err(r) = auth::require(&user, Perm::HrRead) {
        return r;
    }
    match groups::get_effective_members(&pool, *id).await {
        Ok(m) => HttpResponse::Ok().json(m),
        Err(e) => sqlx_error_to_http(e),
    }
}

#[post("/group/{id}/member")]
async fn post_member(
    pool: web::Data<sqlx::MySqlPool>,
    user: Option<CurrentUser>,
    id: web::Path<i32>,
    body: web::Json<groups::NewMembership>,
) -> impl Responder {
    if let Err(r) = auth::require(&user, Perm::HrWrite) {
        return r;
    }
    if let Err(r) = require_manage_if_privileged(&pool, &user, *id).await {
        return r;
    }
    match groups::add_member(&pool, *id, body.member_id).await {
        Ok(_) => HttpResponse::Ok().finish(),
        Err(e) => change_error_to_http(e),
    }
}

#[delete("/group/{id}/member/{member_id}")]
async fn delete_member(
    pool: web::Data<sqlx::MySqlPool>,
    user: Option<CurrentUser>,
    path: web::Path<(i32, i32)>,
) -> impl Responder {
    let (id, member_id) = *path;
    if let Err(r) = auth::require(&user, Perm::HrWrite) {
        return r;
    }
    if let Err(r) = require_manage_if_privileged(&pool, &user, id).await {
        return r;
    }
    match groups::remove_member(&pool, id, member_id).await {
        Ok(_) => HttpResponse::Ok().finish(),
        Err(e) => change_error_to_http(e),
    }
}

#[get("/principal/{id}/groups")]
async fn get_groups_of(
    pool: web::Data<sqlx::MySqlPool>,
    user: Option<CurrentUser>,
    id: web::Path<i32>,
) -> impl Responder {
    if let Err(r) = auth::require(&user, Perm::HrRead) {
        return r;
    }
    match groups::get_groups_of(&pool, *id).await {
        Ok(g) => HttpResponse::Ok().json(g),
        Err(e) => sqlx_error_to_http(e),
    }
}

#[get("/principal/{id}/effective_groups")]
async fn get_effective_groups_of(
    pool: web::Data<sqlx::MySqlPool>,
    user: Option<CurrentUser>,
    id: web::Path<i32>,
) -> impl Responder {
    if let Err(r) = auth::require(&user, Perm::HrRead) {
        return r;
    }
    match groups::get_effective_groups_of(&pool, *id).await {
        Ok(g) => HttpResponse::Ok().json(g),
        Err(e) => sqlx_error_to_http(e),
    }
}
