use actix_web::web;
use crate::handlers;

pub fn posts_config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/posts")
            .route("", web::post().to(handlers::create_post))
            .route("", web::get().to(handlers::get_posts))
            .route("/{id}", web::put().to(handlers::update_post))
            .route("/{id}", web::delete().to(handlers::delete_post))
            .route("/{id}", web::get().to(handlers::get_post_by_id))
    );
}