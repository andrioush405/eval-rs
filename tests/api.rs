use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use tower::ServiceExt;

use eval_rs::graphql::build_schema;
use eval_rs::{app, run_migrations, store};

const VALID: &str = r#"{"prompt":"Explain a deadlock","model_a":"atlas","response_a":"Two locks waiting on each other.","model_b":"orion","response_b":"A lock thing."}"#;

async fn pool() -> sqlx::SqlitePool {
    // One in-memory connection so the schema and rows persist across queries.
    let pool = store::connect("sqlite::memory:", 1).await.unwrap();
    run_migrations(&pool).await.unwrap();
    pool
}

async fn body_json(res: axum::response::Response) -> serde_json::Value {
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    serde_json::from_slice(&bytes).unwrap()
}

fn post(uri: &str, body: &str) -> Request<Body> {
    Request::builder()
        .method("POST")
        .uri(uri)
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .unwrap()
}

#[tokio::test]
async fn rest_create_then_get() {
    let app = app(pool().await);

    let res = app.clone().oneshot(post("/evaluations", VALID)).await.unwrap();
    assert_eq!(res.status(), StatusCode::CREATED);

    let created = body_json(res).await;
    let id = created["id"].as_i64().unwrap();

    let res = app
        .oneshot(Request::get(format!("/evaluations/{id}")).body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
}

#[tokio::test]
async fn rest_validation_rejects_empty_prompt() {
    let app = app(pool().await);
    let body = r#"{"prompt":"","model_a":"a","response_a":"x","model_b":"b","response_b":"y"}"#;
    let res = app.oneshot(post("/evaluations", body)).await.unwrap();
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn rest_get_missing_returns_404() {
    let app = app(pool().await);
    let res = app
        .oneshot(Request::get("/evaluations/9999").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn rest_bad_verdict_rejected() {
    let app = app(pool().await);

    let created = body_json(app.clone().oneshot(post("/evaluations", VALID)).await.unwrap()).await;
    let id = created["id"].as_i64().unwrap();

    let res = app
        .oneshot(post(&format!("/evaluations/{id}/ratings"), r#"{"verdict":"best"}"#))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn graphql_create_rate_and_stats() {
    let schema = build_schema(pool().await);

    let create = r#"mutation {
        createEvaluation(input: {
            prompt: "Explain a deadlock",
            modelA: "atlas", responseA: "Two locks waiting on each other.",
            modelB: "orion", responseB: "A lock thing."
        }) { id }
    }"#;
    let res = schema.execute(create).await;
    assert!(res.errors.is_empty(), "create errors: {:?}", res.errors);

    let data = serde_json::to_value(&res.data).unwrap();
    let id = data["createEvaluation"]["id"].as_i64().unwrap();

    let rate = format!(
        r#"mutation {{ addRating(evaluationId: {id}, verdict: A, note: "clearer") {{ id }} }}"#
    );
    let res = schema.execute(rate).await;
    assert!(res.errors.is_empty(), "rate errors: {:?}", res.errors);

    let res = schema
        .execute("query { stats { total decided aWinRate counts { a b tie bothWeak } } }")
        .await;
    assert!(res.errors.is_empty(), "stats errors: {:?}", res.errors);
    let stats = serde_json::to_value(&res.data).unwrap();
    assert_eq!(stats["stats"]["counts"]["a"], 1);
    assert_eq!(stats["stats"]["aWinRate"], 1.0);
}

#[tokio::test]
async fn graphql_missing_evaluation_errors() {
    let schema = build_schema(pool().await);
    let res = schema.execute("query { evaluation(id: 4242) { id } }").await;
    assert!(!res.errors.is_empty());
}