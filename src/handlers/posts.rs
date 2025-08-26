use actix_web::{web, HttpResponse, Result};
use uuid::Uuid;
use crate::schemas::{CreatePostRequest, UpdatePostRequest};
use crate::services::posts::PostsService;

pub async fn create_post(
    service: web::Data<PostsService>,
    payload: web::Json<CreatePostRequest>
) -> Result<HttpResponse> {
    match service.create_post(payload.into_inner()).await {
        Ok(post) => Ok(HttpResponse::Ok().json(post)),
        Err(err) => Ok(HttpResponse::BadRequest().json(format!("{:?}", err)))
    }
}

pub async fn get_post_by_id(
    service: web::Data<PostsService>,
    id: web::Path<Uuid>
) -> Result<HttpResponse> {
    match service.get_post(id.into_inner()).await {
       Ok(Some(post)) => Ok(HttpResponse::Ok().json(post)),
        Ok(None) => Ok(HttpResponse::NotFound().json("Post not found")),
        Err(err) => Ok(HttpResponse::InternalServerError().json(format!("{:?}", err)))
    }
}

pub async fn get_posts(
    service: web::Data<PostsService>,
) -> Result<HttpResponse> {
    match service.get_all_posts().await {
        Ok(posts) => Ok(HttpResponse::Ok().json(posts)),
        Err(err) => Ok(HttpResponse::InternalServerError().json(format!("{:?}", err)))
    }
}

pub async fn update_post(
    service: web::Data<PostsService>,
    id: web::Path<Uuid>,
    payload: web::Json<UpdatePostRequest>
) -> Result<HttpResponse> {
    match service.update_post(id.into_inner(), payload.into_inner()).await {
        Ok(Some(post)) => Ok(HttpResponse::Ok().json(post)),
        Ok(None) => Ok(HttpResponse::NotFound().json("Post not found")),
        Err(err) => Ok(HttpResponse::InternalServerError().json(format!("{:?}", err)))
    }
}

pub async fn delete_post(
    service: web::Data<PostsService>,
    id: web::Path<Uuid>
) -> Result<HttpResponse> {
    match service.delete_post(id.into_inner()).await {
        Ok(true) => Ok(HttpResponse::Ok().json("Post deleted")),
        Ok(false) => Ok(HttpResponse::NotFound().json("Post not found")),
        Err(err) => Ok(HttpResponse::InternalServerError().json(format!("{:?}", err)))
    }
}