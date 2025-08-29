mod config;
mod repositories;
mod services;
mod middleware;
mod models;
mod schemas;
mod handlers;
mod routes;
mod auth;

use actix_web::{web, App, HttpServer};
use actix_web_httpauth::middleware::HttpAuthentication;
use crate::services::PostsService;
use crate::config::{create_pool};
use crate::config::settings::get_settings;
use crate::middleware::jwt_middleware;

#[actix_web::main]
async fn main() -> std::io::Result<()>{
    let settings = get_settings().unwrap();
    let pool = create_pool().await.unwrap();
    let posts_service = web::Data::new(PostsService::new(pool.clone()));

    HttpServer::new( move || {
        App::new()
            .app_data(posts_service.clone())
            .configure(routes::posts_config)
    })
        .bind(format!("{}:{}", settings.host, settings.port))?
        .run()
        .await
}
