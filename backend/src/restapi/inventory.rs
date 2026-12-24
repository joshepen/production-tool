use crate::db::inventory;
use crate::db::permissions::Perm;
use crate::restapi::auth::{self, CurrentUser};
use crate::restapi::errors::sqlx_error_to_http;
use actix_web::{HttpResponse, Responder, get, put, web};

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(get_inventory_items);
    cfg.service(get_inventory_item);
    cfg.service(put_inventory_item);
}

#[get("/inventory_items")]
async fn get_inventory_items(
    pool: web::Data<sqlx::MySqlPool>,
    user: Option<CurrentUser>,
) -> impl Responder {
    if let Err(resp) = auth::require(&user, Perm::InventoryRead) {
        return resp;
    }
    match inventory::get_inventory_items(&pool).await {
        Ok(d) => HttpResponse::Ok().json(d),
        Err(e) => sqlx_error_to_http(e),
    }
}

#[get("/inventory_item/{id}")]
async fn get_inventory_item(
    pool: web::Data<sqlx::MySqlPool>,
    user: Option<CurrentUser>,
    id: web::Path<i32>,
) -> impl Responder {
    if let Err(resp) = auth::require(&user, Perm::InventoryRead) {
        return resp;
    }
    match inventory::get_inventory_item(&pool, *id).await {
        Ok(d) => HttpResponse::Ok().json(d),
        Err(e) => sqlx_error_to_http(e),
    }
}

#[put("/inventory_item/{id}")]
async fn put_inventory_item(
    pool: web::Data<sqlx::MySqlPool>,
    user: Option<CurrentUser>,
    id: web::Path<i32>,
    body: web::Json<inventory::InventoryUpdate>,
) -> impl Responder {
    if let Err(resp) = auth::require(&user, Perm::InventoryWrite) {
        return resp;
    }
    match inventory::update_inventory_item(&pool, *id, &body).await {
        Ok(_) => HttpResponse::Ok().finish(),
        Err(e) => sqlx_error_to_http(e),
    }
}
