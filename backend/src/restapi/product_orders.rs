use crate::{
    db::{permissions::Perm, product_orders},
    restapi::{
        auth::{self, CurrentUser},
        errors::{change_error_to_http, sqlx_error_to_http},
    },
};
use actix_web::{HttpResponse, Responder, delete, get, post, put, web};

#[derive(serde::Deserialize)]
pub struct ProductOrderStatusQuery {
    pub status_id: Option<i32>,
}

#[derive(serde::Deserialize)]
pub struct ProductOrderStatusPost {
    pub status_id: i32,
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(get_product_orders);
    cfg.service(get_product_order);
    cfg.service(delete_product_order);
    cfg.service(post_product_order);
    cfg.service(put_product_order);
    cfg.service(set_po_status);
    cfg.service(get_pretty_product_orders);
}

#[get("/product_orders")]
async fn get_product_orders(
    pool: web::Data<sqlx::MySqlPool>,
    user: Option<CurrentUser>,
    query: web::Query<ProductOrderStatusQuery>,
) -> impl Responder {
    if let Err(resp) = auth::require(&user, Perm::OperationsRead) {
        return resp;
    }
    match query.status_id {
        Some(s) => match product_orders::get_product_orders_by_status(&pool, s).await {
            Ok(d) => HttpResponse::Ok().json(d),
            Err(e) => sqlx_error_to_http(e),
        },
        None => match product_orders::get_product_orders(&pool).await {
            Ok(d) => HttpResponse::Ok().json(d),
            Err(e) => sqlx_error_to_http(e),
        },
    }
}

#[get("/pretty_product_orders")]
async fn get_pretty_product_orders(
    pool: web::Data<sqlx::MySqlPool>,
    user: Option<CurrentUser>,
    query: web::Query<ProductOrderStatusQuery>,
) -> impl Responder {
    if let Err(resp) = auth::require(&user, Perm::OperationsRead) {
        return resp;
    }
    match query.status_id {
        Some(s) => match product_orders::get_pretty_product_orders_by_status(&pool, s).await {
            Ok(d) => HttpResponse::Ok().json(d),
            Err(e) => sqlx_error_to_http(e),
        },
        None => match product_orders::get_pretty_product_orders(&pool).await {
            Ok(d) => HttpResponse::Ok().json(d),
            Err(e) => sqlx_error_to_http(e),
        },
    }
}

#[get("/product_order/{id}")]
async fn get_product_order(
    pool: web::Data<sqlx::MySqlPool>,
    user: Option<CurrentUser>,
    id: web::Path<i32>,
) -> impl Responder {
    if let Err(resp) = auth::require(&user, Perm::OperationsRead) {
        return resp;
    }
    match product_orders::get_product_order(&pool, *id).await {
        Ok(po) => HttpResponse::Ok().json(po),
        Err(e) => sqlx_error_to_http(e),
    }
}

#[delete("/product_order/{id}")]
async fn delete_product_order(
    pool: web::Data<sqlx::MySqlPool>,
    user: Option<CurrentUser>,
    id: web::Path<i32>,
) -> impl Responder {
    if let Err(resp) = auth::require(&user, Perm::OperationsWrite) {
        return resp;
    }
    match product_orders::delete_product_order(&pool, *id).await {
        Ok(_) => HttpResponse::Ok().finish(),
        Err(e) => sqlx_error_to_http(e),
    }
}

#[post("/product_order")]
async fn post_product_order(
    pool: web::Data<sqlx::MySqlPool>,
    user: Option<CurrentUser>,
    body: web::Json<product_orders::NewProductOrder>,
) -> impl Responder {
    if let Err(resp) = auth::require(&user, Perm::OperationsWrite) {
        return resp;
    }
    match product_orders::create_product_order(&pool, &body).await {
        Ok(id) => HttpResponse::Ok().body(id.to_string()),
        Err(e) => change_error_to_http(e),
    }
}

#[put("/product_order/{id}")]
async fn put_product_order(
    pool: web::Data<sqlx::MySqlPool>,
    user: Option<CurrentUser>,
    id: web::Path<i32>,
    body: web::Json<product_orders::NewProductOrder>,
) -> impl Responder {
    if let Err(resp) = auth::require(&user, Perm::OperationsWrite) {
        return resp;
    }
    match product_orders::update_product_order(&pool, *id, &body).await {
        Ok(_) => HttpResponse::Ok().finish(),
        Err(e) => change_error_to_http(e),
    }
}

#[post("/product_order/{id}/status")]
async fn set_po_status(
    pool: web::Data<sqlx::MySqlPool>,
    user: Option<CurrentUser>,
    id: web::Path<i32>,
    body: web::Json<ProductOrderStatusPost>,
) -> impl Responder {
    if let Err(resp) = auth::require(&user, Perm::OperationsWrite) {
        return resp;
    }
    match product_orders::set_po_status(&pool, *id, body.status_id).await {
        Ok(_) => HttpResponse::Ok().finish(),
        Err(e) => sqlx_error_to_http(e),
    }
}
