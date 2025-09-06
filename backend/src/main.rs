use std::sync::Arc;

use axum::routing::{delete, get, post};
use tokio::net::TcpListener;
use tower_http::services::ServeDir;

mod database;
mod handlers;
mod models;
mod services;

use crate::{database::Database, handlers::*, services::FeedService};

fn default_level() -> tracing::Level {
    if cfg!(debug_assertions) {
        tracing::Level::DEBUG
    } else {
        tracing::Level::INFO
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize environment
    #[cfg(debug_assertions)]
    {
        println!("Running in debug mode");
        let root_env = std::path::Path::new(".env.local");
        if root_env.exists() {
            dotenvy::from_path(root_env).ok();
        }
    }

    #[cfg(not(debug_assertions))]
    {
        let root_env = std::path::Path::new("../.env");
        let local_env = std::path::Path::new(".env");
        if root_env.exists() {
            dotenvy::from_path(root_env).ok();
        } else if local_env.exists() {
            dotenvy::from_path(local_env).ok();
        }
    }

    let user = std::env::var("POSTGRES_USER").unwrap_or(String::from("postgres"));
    let password = std::env::var("POSTGRES_PASSWORD").unwrap();
    let host = std::env::var("POSTGRES_HOST").unwrap_or(String::from("localhost"));
    let db = std::env::var("POSTGRES_DB").unwrap_or(String::from("postgres"));

    tracing_subscriber::fmt()
        .with_max_level(default_level())
        .with_env_filter("backend=debug,warn")
        .init();

    let database_url = format!("postgresql://{user}:{password}@{host}:5432/{db}");
    tracing::info!("Database URL: {database_url}");

    let database = Arc::new(Database::new(&database_url).await?);
    let feed_service = FeedService::new(Arc::clone(&database));

    let app_state = (database, feed_service);

    let app = axum::Router::new()
        .route("/api/health", get(health_check))
        .route("/api/health/status", get(health_status))
        .route("/api/feeds", get(get_feeds))
        .route("/api/feeds/new", post(add_feed))
        .route("/api/feeds/{id}", delete(delete_feed))
        .fallback_service(ServeDir::new("public"))
        .with_state(app_state);

    let addr = std::env::var("LISTEN_ADDR").unwrap_or(String::from("localhost:4040"));
    let listener = match TcpListener::bind(&addr).await {
        Ok(l) => l,
        Err(e) => {
            tracing::error!("Failed to bind to {addr}: {e:?}");
            std::process::exit(1);
        }
    };

    tracing::info!("Listening on http://{addr}");

    if let Err(e) = axum::serve(listener, app).await {
        tracing::error!("Server error: {e:?}");
        std::process::exit(1);
    }

    Ok(())
}
