use crate::{database::Database, models::Feed};
use std::sync::Arc;

#[derive(Clone)]
pub struct FeedService {
    database: Arc<Database>,
}

impl FeedService {
    pub fn new(database: Arc<Database>) -> Self {
        Self { database }
    }

    pub async fn get_feeds(&self) -> anyhow::Result<Vec<Feed>> {
        let rows = sqlx::query_as::<_, Feed>("SELECT * FROM feeds")
            .fetch_all(&self.database.pool)
            .await?;

        Ok(rows)
    }

    pub async fn get_feed_by_name(&self, name: String) -> anyhow::Result<Feed> {
        let row = sqlx::query_as::<_, Feed>("SELECT id, name, uri FROM feeds WHERE name = $1")
            .bind(name)
            .fetch_one(&self.database.pool)
            .await?;

        Ok(row)
    }

    pub async fn add_feed(&self, feed: Feed) -> anyhow::Result<()> {
        if let Ok(existing) = self.get_feed_by_name(feed.name.clone()).await {
            tracing::warn!(
                "Feed with name '{}' already exists (uri={})",
                existing.name,
                existing.uri,
            );
            anyhow::bail!("Feed with name '{}' already exists", existing.name);
        }

        let result = sqlx::query("INSERT INTO feeds (name, uri) VALUES ($1, $2)")
            .bind(&feed.name)
            .bind(&feed.uri)
            .execute(&self.database.pool)
            .await;

        match result {
            Ok(_) => Ok(()),
            Err(e) => {
                tracing::error!(
                    "Failed to insert feed (name={}, uri={}): {e}",
                    feed.name,
                    feed.uri
                );
                Err(e.into())
            }
        }
    }

    pub async fn delete_feed(&self, id: i32) -> anyhow::Result<()> {
        let result = sqlx::query("DELETE FROM feeds WHERE id = $1")
            .bind(id)
            .execute(&self.database.pool)
            .await;

        match result {
            Ok(res) => {
                if res.rows_affected() == 0 {
                    anyhow::bail!("No feed found with id {}", id);
                }
                Ok(())
            }
            Err(e) => {
                tracing::error!("Failed to delete feed with id {}: {e}", id);
                Err(e.into())
            }
        }
    }
}
