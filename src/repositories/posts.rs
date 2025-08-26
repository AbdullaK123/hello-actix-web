use sqlx::PgPool;
use uuid::Uuid;
use crate::models::Post;
use anyhow::Result;
use crate::schemas::{
    UpdatePostRequest,
    CreatePostRequest
};

#[derive(Clone)]
pub struct PostsRepository {
    pool: PgPool
}

impl PostsRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn get_all(&self) -> Result<Vec<Post>>{
        let result =
            sqlx::query_as!(Post, "SELECT * FROM posts")
                .fetch_all(&self.pool)
                .await?;

        Ok(result)
    }

    pub async fn get_by_id(&self, id: Uuid) -> Result<Option<Post>> {
        let result =
            sqlx::query_as!(Post, "SELECT * FROM posts WHERE id = $1", id)
                .fetch_optional(&self.pool)
                .await?;
        Ok(result)
    }

    pub async fn update(&self, id: Uuid, payload: UpdatePostRequest) -> Result<Option<Post>> {
        let result =
            sqlx::query_as!(
                Post,
                "
                UPDATE
                    posts
                SET
                    title = COALESCE($1, title),
                    content = COALESCE($2, content),
                    updated_at = NOW()
                WHERE
                    id = $3
                RETURNING *
                ",
                payload.title,
                payload.content,
                id
            ).fetch_optional(&self.pool).await?;
        Ok(result)
    }

    pub async fn create(&self, payload: CreatePostRequest) -> Result<Post> {
        let result =
            sqlx::query_as!(
                Post,
                "INSERT INTO posts (title, content) VALUES ($1, $2) RETURNING *",
                payload.title,
                payload.content
            ).fetch_one(&self.pool).await?;
        Ok(result)
    }

    pub async fn delete(&self, id: Uuid) -> Result<bool>{
        let result =
            sqlx::query!("DELETE FROM posts WHERE id = $1", id)
                .execute(&self.pool).await?;
        Ok(result.rows_affected() > 0)
    }
}