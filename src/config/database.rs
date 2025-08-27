use anyhow::Result;
use sqlx::{postgres::PgPoolOptions, PgPool};
use std::time::Duration;
use crate::config::settings::{ get_settings };


pub async fn create_pool() -> Result<PgPool> {
    let settings = get_settings()?;
    let db_url = settings.database_url;
    let pool =
        PgPoolOptions::new()
            .max_connections(10)
            .min_connections(1)
            .acquire_timeout(Duration::from_secs(10))
            .idle_timeout(Duration::from_secs(600))
            .max_lifetime(Duration::from_secs(1800))
            .connect(&db_url)
            .await?;
    Ok(pool)
}