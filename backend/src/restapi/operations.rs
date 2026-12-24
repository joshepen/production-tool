use crate::{
    db::{operations, permissions::Perm},
    restapi::{
        auth::{self, CurrentUser},
        errors::{change_error_to_http, sqlx_error_to_http},
    },
};
use actix_web::{HttpResponse, Responder, get, post, web};

#[derive(serde::Deserialize)]
pub struct OperationsQuery {
    pub work_order_id: i32,
}

#[derive(serde::Deserialize)]
pub struct OperationStatusPost {
    pub status_id: i32,
}

#[derive(serde::Deserialize)]
pub struct OperationAssigneePost {
    pub assignee_id: Option<i32>,
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(get_pretty_operations);
    cfg.service(get_operation);
    cfg.service(get_my_operations);
    cfg.service(update_operation_status);
    cfg.service(start_operation);
    cfg.service(complete_operation);
    cfg.service(update_operation_assignee);
}

#[get("/pretty_operations")]
async fn get_pretty_operations(
    pool: web::Data<sqlx::MySqlPool>,
    user: Option<CurrentUser>,
    query: web::Query<OperationsQuery>,
) -> impl Responder {
    if let Err(resp) = auth::require(&user, Perm::OperationsRead) {
        return resp;
    }
    match operations::get_pretty_operations(&pool, query.work_order_id).await {
        Ok(d) => HttpResponse::Ok().json(d),
        Err(e) => sqlx_error_to_http(e),
    }
}

#[get("/operation/{id}")]
async fn get_operation(
    pool: web::Data<sqlx::MySqlPool>,
    user: Option<CurrentUser>,
    id: web::Path<i32>,
) -> impl Responder {
    if let Err(resp) = auth::require(&user, Perm::OperationsRead) {
        return resp;
    }
    match operations::get_operation(&pool, *id).await {
        Ok(d) => HttpResponse::Ok().json(d),
        Err(e) => sqlx_error_to_http(e),
    }
}

#[post("/operation/{id}/status")]
async fn update_operation_status(
    pool: web::Data<sqlx::MySqlPool>,
    user: Option<CurrentUser>,
    id: web::Path<i32>,
    body: web::Json<OperationStatusPost>,
) -> impl Responder {
    if let Err(resp) = auth::require(&user, Perm::OperationsWrite) {
        return resp;
    }
    match operations::set_operation_status(&pool, *id, body.status_id).await {
        Ok(_) => HttpResponse::Ok().finish(),
        Err(e) => change_error_to_http(e),
    }
}

/// The operations assigned to the current user. Needs no permission.
#[get("/my_operations")]
async fn get_my_operations(pool: web::Data<sqlx::MySqlPool>, user: CurrentUser) -> impl Responder {
    match operations::get_my_operations(&pool, user.id).await {
        Ok(operations) => HttpResponse::Ok().json(operations),
        Err(e) => sqlx_error_to_http(e),
    }
}

/// Starting and completing an operation is open to its assignee as well as to
/// operations.write. Starting a completed operation reopens it, which only
/// operations.write allows.
async fn require_can_work_on(
    pool: &sqlx::MySqlPool,
    user: &CurrentUser,
    id: i32,
    starting: bool,
) -> Result<(), HttpResponse> {
    if user.has(Perm::OperationsWrite) {
        return Ok(());
    }
    let operation = operations::get_operation(pool, id)
        .await
        .map_err(sqlx_error_to_http)?;
    if operation.assignee_id != Some(user.id) {
        return Err(HttpResponse::Forbidden().body(format!(
            "Only the assignee or a user with permission {} can do this",
            Perm::OperationsWrite.name()
        )));
    }
    if starting && operation.completed_at.is_some() {
        return Err(HttpResponse::Conflict().body("This operation is already completed."));
    }
    return Ok(());
}

#[post("/operation/{id}/start")]
async fn start_operation(
    pool: web::Data<sqlx::MySqlPool>,
    user: CurrentUser,
    id: web::Path<i32>,
) -> impl Responder {
    if let Err(resp) = require_can_work_on(&pool, &user, *id, true).await {
        return resp;
    }
    match operations::start_operation(&pool, *id).await {
        Ok(_) => HttpResponse::Ok().finish(),
        Err(e) => change_error_to_http(e),
    }
}

#[post("/operation/{id}/complete")]
async fn complete_operation(
    pool: web::Data<sqlx::MySqlPool>,
    user: CurrentUser,
    id: web::Path<i32>,
) -> impl Responder {
    if let Err(resp) = require_can_work_on(&pool, &user, *id, false).await {
        return resp;
    }
    match operations::complete_operation(&pool, *id).await {
        Ok(_) => HttpResponse::Ok().finish(),
        Err(e) => change_error_to_http(e),
    }
}

#[post("/operation/{id}/assignee")]
async fn update_operation_assignee(
    pool: web::Data<sqlx::MySqlPool>,
    user: Option<CurrentUser>,
    id: web::Path<i32>,
    body: web::Json<OperationAssigneePost>,
) -> impl Responder {
    if let Err(resp) = auth::require(&user, Perm::OperationsWrite) {
        return resp;
    }
    match operations::update_operation_assignee(&pool, *id, body.assignee_id).await {
        Ok(_) => HttpResponse::Ok().finish(),
        Err(e) => sqlx_error_to_http(e),
    }
}
