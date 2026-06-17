pub mod error;
pub mod graphql;
pub mod models;
pub mod rest;
pub mod store;

use async_graphql::http::GraphiQLSource;
use async_graphql_axum::{GraphQLRequest, GraphQLResponse};
use axum::extract::{FromRef, State};
use axum::response::{Html, IntoResponse};
use axum::routing::get;
use axum::Router;
use sqlx::SqlitePool;

use crate::graphql::{build_schema, EvalSchema};

// One state holds both the pool and the schema. FromRef lets each handler pull
// out just the piece it needs, so REST and GraphQL share a single state value.
#[derive(Clone)]
pub struct AppState {
    pub pool: SqlitePool,
    pub schema: EvalSchema,
}

impl FromRef<AppState> for SqlitePool {
    fn from_ref(s: &AppState) -> SqlitePool {
        s.pool.clone()
    }
}

impl FromRef<AppState> for EvalSchema {
    fn from_ref(s: &AppState) -> EvalSchema {
        s.schema.clone()
    }
}

pub async fn run_migrations(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    sqlx::migrate!("./migrations").run(pool).await?;
    Ok(())
}

// Build the full application: REST routes plus the GraphQL endpoint, state applied.
pub fn app(pool: SqlitePool) -> Router {
    let schema = build_schema(pool.clone());
    let state = AppState { pool, schema };

    rest::routes()
        .route("/graphql", get(graphiql).post(graphql_handler))
        .with_state(state)
}

async fn graphql_handler(State(schema): State<EvalSchema>, req: GraphQLRequest) -> GraphQLResponse {
    schema.execute(req.into_inner()).await.into()
}

async fn graphiql() -> impl IntoResponse {
    Html(GraphiQLSource::build().endpoint("/graphql").finish())
}
