use crate::db::user_groups::{self, AddMemberError};
use crate::restapi::errors::sqlx_error_to_http;
use actix_web::{HttpResponse, Responder, delete, get, post, put, web};

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(get_user_groups);
    cfg.service(get_user_group);
    cfg.service(delete_user_group);
    cfg.service(post_user_group);
    cfg.service(put_user_group);
    cfg.service(get_members);
    cfg.service(post_member);
    cfg.service(delete_member);
    cfg.service(get_groups_of);
    cfg.service(get_effective_groups_of);
}

#[get("/user_groups")]
async fn get_user_groups(pool: web::Data<sqlx::MySqlPool>) -> impl Responder {
    match user_groups::get_user_groups(&pool).await {
        Ok(g) => HttpResponse::Ok().json(g),
        Err(e) => sqlx_error_to_http(e),
    }
}

#[get("/user_group/{id}")]
async fn get_user_group(pool: web::Data<sqlx::MySqlPool>, id: web::Path<i32>) -> impl Responder {
    match user_groups::get_user_group(&pool, *id).await {
        Ok(g) => HttpResponse::Ok().json(g),
        Err(e) => sqlx_error_to_http(e),
    }
}

#[delete("/user_group/{id}")]
async fn delete_user_group(pool: web::Data<sqlx::MySqlPool>, id: web::Path<i32>) -> impl Responder {
    match user_groups::delete_user_group(&pool, *id).await {
        Ok(_) => HttpResponse::Ok().finish(),
        Err(e) => sqlx_error_to_http(e),
    }
}

#[post("/user_group")]
async fn post_user_group(
    pool: web::Data<sqlx::MySqlPool>,
    body: web::Json<user_groups::NewUserGroup>,
) -> impl Responder {
    match user_groups::create_user_group(&pool, &body).await {
        Ok(id) => HttpResponse::Ok().body(id.to_string()),
        Err(e) => sqlx_error_to_http(e),
    }
}

#[put("/user_group/{id}")]
async fn put_user_group(
    pool: web::Data<sqlx::MySqlPool>,
    id: web::Path<i32>,
    body: web::Json<user_groups::NewUserGroup>,
) -> impl Responder {
    match user_groups::update_user_group(&pool, *id, &body.name).await {
        Ok(_) => HttpResponse::Ok().finish(),
        Err(e) => sqlx_error_to_http(e),
    }
}

#[get("/user_group/{id}/members")]
async fn get_members(pool: web::Data<sqlx::MySqlPool>, id: web::Path<i32>) -> impl Responder {
    match user_groups::get_members(&pool, *id).await {
        Ok(m) => HttpResponse::Ok().json(m),
        Err(e) => sqlx_error_to_http(e),
    }
}

#[post("/user_group/{id}/member")]
async fn post_member(
    pool: web::Data<sqlx::MySqlPool>,
    id: web::Path<i32>,
    body: web::Json<user_groups::NewMembership>,
) -> impl Responder {
    match user_groups::add_member(&pool, *id, body.member_id).await {
        Ok(_) => HttpResponse::Ok().finish(),
        Err(AddMemberError::Cycle) => HttpResponse::Conflict()
            .body("A group cannot contain itself, directly or through nested groups"),
        Err(AddMemberError::Db(e)) => sqlx_error_to_http(e),
    }
}

#[delete("/user_group/{id}/member/{member_id}")]
async fn delete_member(
    pool: web::Data<sqlx::MySqlPool>,
    path: web::Path<(i32, i32)>,
) -> impl Responder {
    let (id, member_id) = *path;
    match user_groups::remove_member(&pool, id, member_id).await {
        Ok(_) => HttpResponse::Ok().finish(),
        Err(e) => sqlx_error_to_http(e),
    }
}

#[get("/principal/{id}/groups")]
async fn get_groups_of(pool: web::Data<sqlx::MySqlPool>, id: web::Path<i32>) -> impl Responder {
    match user_groups::get_groups_of(&pool, *id).await {
        Ok(g) => HttpResponse::Ok().json(g),
        Err(e) => sqlx_error_to_http(e),
    }
}

#[get("/principal/{id}/effective_groups")]
async fn get_effective_groups_of(
    pool: web::Data<sqlx::MySqlPool>,
    id: web::Path<i32>,
) -> impl Responder {
    match user_groups::get_effective_groups_of(&pool, *id).await {
        Ok(g) => HttpResponse::Ok().json(g),
        Err(e) => sqlx_error_to_http(e),
    }
}
