use actix_web::web;

pub mod auth;
pub mod blueprints;
pub mod errors;
pub mod groups;
pub mod inventory;
pub mod operations;
pub mod parts;
pub mod permissions;
pub mod product_orders;
pub mod statuses;
pub mod users;
pub mod work_centers;
pub mod work_orders;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.configure(users::configure);
    cfg.configure(groups::configure);
    cfg.configure(permissions::configure);
    cfg.configure(inventory::configure);
    cfg.configure(parts::configure);
    cfg.configure(blueprints::configure);
    cfg.configure(product_orders::configure);
    cfg.configure(statuses::configure);
    cfg.configure(work_centers::configure);
    cfg.configure(work_orders::configure);
    cfg.configure(operations::configure);
}
