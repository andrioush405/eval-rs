use std::str::FromStr;

use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::{FromRow, SqlitePool};

use crate::error::AppError;
use crate::models::{Evaluation, NewEvaluation, Rating, Stats, Verdict, VerdictCounts};

#[derive(FromRow)]
struct EvalRow {
    id: i64,
    prompt: String,
    model_a: String,
    response_a: String,
    model_b: String,
    response_b: String,
    created_at: String,
}

#[derive(FromRow)]
struct RatingRow {
    id: i64,
    verdict: String,
    note: Option<String>,
    created_at: String,
}

// Build a pool with foreign keys on. max_connections is configurable so tests
// can pin a single in-memory connection while the binary uses several.
pub async fn connect(url: &str, max_connections: u32) -> Result<SqlitePool, AppError> {
    let options = SqliteConnectOptions::from_str(url)?
        .create_if_missing(true)
        .foreign_keys(true);

    let pool = SqlitePoolOptions::new()
        .max_connections(max_connections)
        .connect_with(options)
        .await?;
    Ok(pool)
}

pub async fn create(pool: &SqlitePool, input: &NewEvaluation) -> Result<Evaluation, AppError> {
    let id = sqlx::query(
        "INSERT INTO evaluations (prompt, model_a, response_a, model_b, response_b)
         VALUES (?, ?, ?, ?, ?)",
    )
    .bind(&input.prompt)
    .bind(&input.model_a)
    .bind(&input.response_a)
    .bind(&input.model_b)
    .bind(&input.response_b)
    .execute(pool)
    .await?
    .last_insert_rowid();

    get(pool, id).await
}

pub async fn get(pool: &SqlitePool, id: i64) -> Result<Evaluation, AppError> {
    let row: Option<EvalRow> = sqlx::query_as(
        "SELECT id, prompt, model_a, response_a, model_b, response_b, created_at
         FROM evaluations WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;

    let row = row.ok_or(AppError::NotFound)?;
    let ratings = ratings_for(pool, row.id).await?;
    Ok(into_evaluation(row, ratings))
}

pub async fn list(pool: &SqlitePool, limit: i64, offset: i64) -> Result<Vec<Evaluation>, AppError> {
    let rows: Vec<EvalRow> = sqlx::query_as(
        "SELECT id, prompt, model_a, response_a, model_b, response_b, created_at
         FROM evaluations ORDER BY id DESC LIMIT ? OFFSET ?",
    )
    .bind(limit)
    .bind(offset)
    .fetch_all(pool)
    .await?;

    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        let ratings = ratings_for(pool, row.id).await?;
        out.push(into_evaluation(row, ratings));
    }
    Ok(out)
}

pub async fn add_rating(
    pool: &SqlitePool,
    eval_id: i64,
    verdict: Verdict,
    note: Option<String>,
) -> Result<Evaluation, AppError> {
    // Confirm the parent exists so the caller gets NotFound, not a FK error.
    get(pool, eval_id).await?;

    sqlx::query("INSERT INTO ratings (evaluation_id, verdict, note) VALUES (?, ?, ?)")
        .bind(eval_id)
        .bind(verdict.as_str())
        .bind(note)
        .execute(pool)
        .await?;

    get(pool, eval_id).await
}

pub async fn stats(pool: &SqlitePool) -> Result<Stats, AppError> {
    let total: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM evaluations")
        .fetch_one(pool)
        .await?;
    let rated: i64 = sqlx::query_scalar("SELECT COUNT(DISTINCT evaluation_id) FROM ratings")
        .fetch_one(pool)
        .await?;

    let rows: Vec<(String, i64)> = sqlx::query_as("SELECT verdict, COUNT(*) FROM ratings GROUP BY verdict")
        .fetch_all(pool)
        .await?;

    let mut counts = VerdictCounts { a: 0, b: 0, tie: 0, both_weak: 0 };
    for (verdict, n) in rows {
        match verdict.as_str() {
            "a" => counts.a = n,
            "b" => counts.b = n,
            "tie" => counts.tie = n,
            "both_weak" => counts.both_weak = n,
            _ => {}
        }
    }

    let decided = counts.a + counts.b;
    let a_win_rate = (decided > 0).then(|| counts.a as f64 / decided as f64);

    Ok(Stats { total, rated, decided, a_win_rate, counts })
}

async fn ratings_for(pool: &SqlitePool, eval_id: i64) -> Result<Vec<Rating>, AppError> {
    let rows: Vec<RatingRow> = sqlx::query_as(
        "SELECT id, verdict, note, created_at FROM ratings WHERE evaluation_id = ? ORDER BY id",
    )
    .bind(eval_id)
    .fetch_all(pool)
    .await?;

    rows.into_iter()
        .map(|r| {
            Ok(Rating {
                id: r.id,
                verdict: Verdict::parse(&r.verdict)?,
                note: r.note,
                created_at: r.created_at,
            })
        })
        .collect()
}

fn into_evaluation(row: EvalRow, ratings: Vec<Rating>) -> Evaluation {
    Evaluation {
        id: row.id,
        prompt: row.prompt,
        model_a: row.model_a,
        response_a: row.response_a,
        model_b: row.model_b,
        response_b: row.response_b,
        created_at: row.created_at,
        ratings,
    }
}
