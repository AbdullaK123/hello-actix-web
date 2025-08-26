use sqlx::PgPool;
use crate::repositories::PostsRepository;
use anyhow::Result;
use crate::models::Post;
use crate::schemas::posts::CreatePostRequest;
use uuid::Uuid;
use anyhow::bail;
use crate::schemas::UpdatePostRequest;

#[derive( Clone )]
pub struct PostsService {
    repo: PostsRepository
}

impl PostsService {
    pub fn new(pool: PgPool) -> Self {
        Self {
            repo: PostsRepository::new(pool)
        }
    }

    fn validate_create_payload(&self, payload: &CreatePostRequest) -> Result<()> {
        if payload.title.trim().is_empty() {
            bail!("Title cannot be empty");
        }

        if payload.content.trim().is_empty() {
            bail!("Content cannot be empty");
        }
        Ok(())
    }

    fn validate_update_payload(&self, payload: &UpdatePostRequest) -> Result<()> {
        if let Some(title) = &payload.title {
            if title.trim().is_empty() {
                bail!("Title cannot be empty");
            }
        }
        if let Some(content) = &payload.content {
            if content.trim().is_empty() {
                bail!("Content cannot be empty");
            }
        }
        Ok(())
    }

    pub async fn create_post(&self, payload: CreatePostRequest) -> Result<Post> {
        // Basic validation
        self.validate_create_payload(&payload)?;

        // Clean up the input
        let clean_payload = CreatePostRequest {
            title: payload.title.trim().to_string(),
            content: payload.content.trim().to_string(),
        };

        self.repo.create(clean_payload).await
    }

    pub async fn get_all_posts(&self) -> Result<Vec<Post>> {
        self.repo.get_all().await
    }

    pub async fn get_post(&self, id: Uuid) -> Result<Option<Post>> {
        self.repo.get_by_id(id).await
    }

    pub async fn delete_post(&self, id: Uuid) -> Result<bool> {
        self.repo.delete(id).await
    }

    pub async fn update_post(&self, id: Uuid, payload: UpdatePostRequest) -> Result<Option<Post>> {
        self.validate_update_payload(&payload)?;
        self.repo.update(id, payload).await
    }
}