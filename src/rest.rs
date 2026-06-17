use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use sqlx::SqlitePool;

use crate::error::AppError;
use crate::models::{Evaluation, NewEvaluation, Stats, Verdict};
use crate::{store, AppState};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/health", get(health))
        .route("/evaluations", post(create).get(list))
        .route("/evaluations/{id}", get(get_one))
        .route("/evaluations/{id}/ratings", post(add_rating))
        .route("/stats", get(stats))
}

async fn health() -> Json<serde_json::Value> {
    Json(serde_json::json!({ "status": "ok" }))
}

async fn create(
    State(pool): State<SqlitePool>,
    Json(body): Json<NewEvaluation>,
) -> Result<(StatusCode, Json<Evaluation>), AppError> {
    body.validate()?;
    let created = store::create(&pool, &body).await?;
    Ok((StatusCode::CREATED, Json(created)))
}

#[derive(Deserialize)]
struct Page {
    limit: Option<i64>,
    offset: Option<i64>,
}

async fn list(
    State(pool): State<SqlitePool>,
    Query(page): Query<Page>,
) -> Result<Json<Vec<Evaluation>>, AppError> {
    let rows = store::list(&pool, page.limit.unwrap_or(50), page.offset.unwrap_or(0)).await?;
    Ok(Json(rows))
}

async fn get_one(
    State(pool): State<SqlitePool>,
    Path(id): Path<i64>,
) -> Result<Json<Evaluation>, AppError> {
    Ok(Json(store::get(&pool, id).await?))
}

#[derive(Deserialize)]
struct RatingBody {
    verdict: String,
    note: Option<String>,
}

async fn add_rating(
    State(pool): State<SqlitePool>,
    Path(id): Path<i64>,
    Json(body): Json<RatingBody>,
) -> Result<Json<Evaluation>, AppError> {
    let verdict = Verdict::parse(&body.verdict)?;
    Ok(Json(store::add_rating(&pool, id, verdict, body.note).await?))
}

async fn stats(State(pool): State<SqlitePool>) -> Result<Json<Stats>, AppError> {
    Ok(Json(store::stats(&pool).await?))
}
