use axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Json, Response},
};
use serde_json::json;
use std::sync::Arc;

use crate::{database::Database, models::Feed, services::FeedService};

pub async fn health_check() -> impl IntoResponse {
    "OK"
}

pub async fn health_status() -> impl IntoResponse {
    StatusCode::NOT_IMPLEMENTED
}

pub async fn get_feeds(
    State((_, feed_service)): State<(Arc<Database>, FeedService)>,
) -> impl IntoResponse {
    Json(feed_service.get_feeds().await.unwrap_or(Vec::new()))
}

pub async fn add_feed(
    State((_, feed_service)): State<(Arc<Database>, FeedService)>,
    Json(feed): Json<Feed>,
) -> Response {
    match feed_service.add_feed(feed).await {
        Ok(_) => (
            axum::http::StatusCode::CREATED,
            Json(json!({ "message": "Feed added successfully" })),
        )
            .into_response(),
        Err(e) => {
            // Try to interpret the error
            if let Some(sqlx_err) = e.downcast_ref::<sqlx::Error>() {
                match sqlx_err {
                    sqlx::Error::Database(db_err) if db_err.code().as_deref() == Some("23505") => {
                        // 23505 = unique_violation in Postgres
                        (
                            axum::http::StatusCode::CONFLICT,
                            Json(json!({
                                "message": "Feed already exists"
                            })),
                        )
                            .into_response()
                    }
                    _ => {
                        tracing::error!("SQLx error: {sqlx_err}");
                        (
                            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                            Json(json!({
                                "message": "Database error while adding feed"
                            })),
                        )
                            .into_response()
                    }
                }
            } else if e.to_string().contains("already exists") {
                (
                    axum::http::StatusCode::CONFLICT,
                    Json(json!({
                        "message": "Feed already exists"
                    })),
                )
                    .into_response()
            } else {
                tracing::error!("Unexpected error: {e}");
                (
                    axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({
                        "message": "An unexpected error occurred"
                    })),
                )
                    .into_response()
            }
        }
    }
}

pub async fn delete_feed(
    State((_, feed_service)): State<(Arc<Database>, FeedService)>,
    axum::extract::Path(id): axum::extract::Path<i32>,
) -> Response {
    match feed_service.delete_feed(id).await {
        Ok(_) => (
            axum::http::StatusCode::OK,
            Json(json!({ "message": "Feed deleted successfully" })),
        )
            .into_response(),
        Err(e) => {
            tracing::error!("Error deleting feed with id {}: {}", id, e);
            (
                axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({
                    "message": "An error occurred while deleting the feed"
                })),
            )
                .into_response()
        }
    }
}