use crate::db::groups::{self, AddMemberError};
use crate::restapi::errors::sqlx_error_to_http;
use actix_web::{HttpResponse, Responder, delete, get, post, put, web};

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(get_groups);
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

#[get("/groups")]
async fn get_groups(pool: web::Data<sqlx::MySqlPool>) -> impl Responder {
    match groups::get_groups(&pool).await {
        Ok(g) => HttpResponse::Ok().json(g),
        Err(e) => sqlx_error_to_http(e),
    }
}

#[get("/group_edges")]
async fn get_group_edges(pool: web::Data<sqlx::MySqlPool>) -> impl Responder {
    match groups::get_group_edges(&pool).await {
        Ok(e) => HttpResponse::Ok().json(e),
        Err(e) => sqlx_error_to_http(e),
    }
}

#[get("/group/{id}")]
async fn get_group(pool: web::Data<sqlx::MySqlPool>, id: web::Path<i32>) -> impl Responder {
    match groups::get_group(&pool, *id).await {
        Ok(g) => HttpResponse::Ok().json(g),
        Err(e) => sqlx_error_to_http(e),
    }
}

#[delete("/group/{id}")]
async fn delete_group(pool: web::Data<sqlx::MySqlPool>, id: web::Path<i32>) -> impl Responder {
    match groups::delete_group(&pool, *id).await {
        Ok(_) => HttpResponse::Ok().finish(),
        Err(e) => sqlx_error_to_http(e),
    }
}

#[post("/group")]
async fn post_group(
    pool: web::Data<sqlx::MySqlPool>,
    body: web::Json<groups::NewGroup>,
) -> impl Responder {
    match groups::create_group(&pool, &body).await {
        Ok(id) => HttpResponse::Ok().body(id.to_string()),
        Err(e) => sqlx_error_to_http(e),
    }
}

#[put("/group/{id}")]
async fn put_group(
    pool: web::Data<sqlx::MySqlPool>,
    id: web::Path<i32>,
    body: web::Json<groups::NewGroup>,
) -> impl Responder {
    match groups::update_group(&pool, *id, &body.name).await {
        Ok(g) => HttpResponse::Ok().json(g),
        Err(e) => sqlx_error_to_http(e),
    }
}

#[get("/group/{id}/members")]
async fn get_members(pool: web::Data<sqlx::MySqlPool>, id: web::Path<i32>) -> impl Responder {
    match groups::get_members(&pool, *id).await {
        Ok(m) => HttpResponse::Ok().json(m),
        Err(e) => sqlx_error_to_http(e),
    }
}

#[get("/group/{id}/effective_members")]
async fn get_effective_members(
    pool: web::Data<sqlx::MySqlPool>,
    id: web::Path<i32>,
) -> impl Responder {
    match groups::get_effective_members(&pool, *id).await {
        Ok(m) => HttpResponse::Ok().json(m),
        Err(e) => sqlx_error_to_http(e),
    }
}

#[post("/group/{id}/member")]
async fn post_member(
    pool: web::Data<sqlx::MySqlPool>,
    id: web::Path<i32>,
    body: web::Json<groups::NewMembership>,
) -> impl Responder {
    match groups::add_member(&pool, *id, body.member_id).await {
        Ok(_) => HttpResponse::Ok().finish(),
        Err(AddMemberError::Cycle) => HttpResponse::Conflict()
            .body("A group cannot contain itself, directly or through nested groups"),
        Err(AddMemberError::Db(e)) => sqlx_error_to_http(e),
    }
}

#[delete("/group/{id}/member/{member_id}")]
async fn delete_member(
    pool: web::Data<sqlx::MySqlPool>,
    path: web::Path<(i32, i32)>,
) -> impl Responder {
    let (id, member_id) = *path;
    match groups::remove_member(&pool, id, member_id).await {
        Ok(_) => HttpResponse::Ok().finish(),
        Err(e) => sqlx_error_to_http(e),
    }
}

#[get("/principal/{id}/groups")]
async fn get_groups_of(pool: web::Data<sqlx::MySqlPool>, id: web::Path<i32>) -> impl Responder {
    match groups::get_groups_of(&pool, *id).await {
        Ok(g) => HttpResponse::Ok().json(g),
        Err(e) => sqlx_error_to_http(e),
    }
}

#[get("/principal/{id}/effective_groups")]
async fn get_effective_groups_of(
    pool: web::Data<sqlx::MySqlPool>,
    id: web::Path<i32>,
) -> impl Responder {
    match groups::get_effective_groups_of(&pool, *id).await {
        Ok(g) => HttpResponse::Ok().json(g),
        Err(e) => sqlx_error_to_http(e),
    }
}
