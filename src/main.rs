mod config;
mod repositories;
mod services;
mod middleware;
mod models;
mod schemas;
mod handlers;
mod routes;

use actix_web::{web, App, HttpServer};
use crate::services::PostsService;
use crate::config::{create_pool};
use dotenvy::dotenv;

#[actix_web::main]
async fn main() -> std::io::Result<()>{
    dotenv().ok();
    let pool = create_pool().await.unwrap();
    let posts_service = web::Data::new(PostsService::new(pool.clone()));

    HttpServer::new( move || {
        App::new()
            .app_data(posts_service.clone())
            .configure(routes::posts_config)
    })
        .bind("127.0.0.1:8080")?
        .run()
        .await
}
