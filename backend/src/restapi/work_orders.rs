use crate::{
    db::{permissions::Perm, work_orders},
    restapi::{
        auth::{self, CurrentUser},
        errors::{change_error_to_http, sqlx_error_to_http},
    },
};
use actix_web::{HttpResponse, Responder, delete, get, post, web};

#[derive(serde::Deserialize)]
pub struct WorkOrdersQuery {
    pub product_order_id: i32,
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(get_work_orders);
    cfg.service(get_pretty_work_orders);
    cfg.service(get_work_order);
    cfg.service(get_pretty_work_order);
    cfg.service(get_work_order_parts);
    cfg.service(delete_work_order);
    cfg.service(post_work_order);
}

#[get("/work_orders")]
async fn get_work_orders(
    pool: web::Data<sqlx::MySqlPool>,
    user: Option<CurrentUser>,
    query: web::Query<WorkOrdersQuery>,
) -> impl Responder {
    if let Err(resp) = auth::require(&user, Perm::OperationsRead) {
        return resp;
    }
    match work_orders::get_work_orders(&pool, query.product_order_id).await {
        Ok(d) => HttpResponse::Ok().json(d),
        Err(e) => sqlx_error_to_http(e),
    }
}

#[get("/pretty_work_orders")]
async fn get_pretty_work_orders(
    pool: web::Data<sqlx::MySqlPool>,
    user: Option<CurrentUser>,
    query: web::Query<WorkOrdersQuery>,
) -> impl Responder {
    if let Err(resp) = auth::require(&user, Perm::OperationsRead) {
        return resp;
    }
    match work_orders::get_pretty_work_orders(&pool, query.product_order_id).await {
        Ok(d) => HttpResponse::Ok().json(d),
        Err(e) => sqlx_error_to_http(e),
    }
}

#[get("/work_order/{id}")]
async fn get_work_order(
    pool: web::Data<sqlx::MySqlPool>,
    user: Option<CurrentUser>,
    id: web::Path<i32>,
) -> impl Responder {
    if let Err(resp) = auth::require(&user, Perm::OperationsRead) {
        return resp;
    }
    match work_orders::get_work_order(&pool, *id).await {
        Ok(d) => HttpResponse::Ok().json(d),
        Err(e) => sqlx_error_to_http(e),
    }
}

#[get("/pretty_work_order/{id}")]
async fn get_pretty_work_order(
    pool: web::Data<sqlx::MySqlPool>,
    user: Option<CurrentUser>,
    id: web::Path<i32>,
) -> impl Responder {
    if let Err(resp) = auth::require(&user, Perm::OperationsRead) {
        return resp;
    }
    match work_orders::get_pretty_work_order(&pool, *id).await {
        Ok(d) => HttpResponse::Ok().json(d),
        Err(e) => sqlx_error_to_http(e),
    }
}

#[get("/work_order/{id}/parts")]
async fn get_work_order_parts(
    pool: web::Data<sqlx::MySqlPool>,
    user: Option<CurrentUser>,
    id: web::Path<i32>,
) -> impl Responder {
    if let Err(resp) = auth::require(&user, Perm::OperationsRead) {
        return resp;
    }
    match work_orders::get_work_order_parts(&pool, *id).await {
        Ok(d) => HttpResponse::Ok().json(d),
        Err(e) => sqlx_error_to_http(e),
    }
}

#[delete("/work_order/{id}")]
async fn delete_work_order(
    pool: web::Data<sqlx::MySqlPool>,
    user: Option<CurrentUser>,
    id: web::Path<i32>,
) -> impl Responder {
    if let Err(resp) = auth::require(&user, Perm::OperationsWrite) {
        return resp;
    }
    match work_orders::delete_work_order(&pool, *id).await {
        Ok(_) => HttpResponse::Ok().finish(),
        Err(e) => sqlx_error_to_http(e),
    }
}

#[post("/work_order")]
async fn post_work_order(
    pool: web::Data<sqlx::MySqlPool>,
    user: Option<CurrentUser>,
    body: web::Json<work_orders::NewWorkOrder>,
) -> impl Responder {
    if let Err(resp) = auth::require(&user, Perm::OperationsWrite) {
        return resp;
    }
    match work_orders::create_work_orders(&pool, &body).await {
        Ok(id) => HttpResponse::Ok().body(id.to_string()),
        Err(e) => change_error_to_http(e),
    }
}
