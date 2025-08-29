use actix_web::web;
use actix_web_httpauth::middleware::HttpAuthentication;
use crate::handlers;
use crate::middleware::jwt_middleware;

pub fn posts_config(cfg: &mut web::ServiceConfig) {

    let auth = HttpAuthentication::bearer(jwt_middleware);
    
    cfg.service(
        web::scope("/posts")
            .wrap(auth)
            .route("", web::post().to(handlers::create_post))
            .route("", web::get().to(handlers::get_posts))
            .route("/{id}", web::put().to(handlers::update_post))
            .route("/{id}", web::delete().to(handlers::delete_post))
            .route("/{id}", web::get().to(handlers::get_post_by_id))
    );
}