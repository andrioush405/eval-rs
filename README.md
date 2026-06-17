# eval-rs

A model-evaluation backend in Rust, serving the same data over REST and GraphQL. Post a prompt with two model answers, raters pick the better one, and the service tracks win rates. Built on axum, async-graphql, and sqlx with SQLite.

REST and GraphQL run on one store and one set of queries, so the two surfaces can't drift. Add a field once and both pick it up.

## Running it

```bash
cargo run
```

Migrations run on startup. REST is at the root; GraphQL (with the GraphiQL explorer) is at `/graphql`.

```bash
curl -X POST localhost:8080/evaluations -H "Content-Type: application/json" \
  -d '{"prompt":"Explain a deadlock","model_a":"atlas","response_a":"Two locks waiting on each other.","model_b":"orion","response_b":"A lock thing."}'

curl localhost:8080/stats
```

GraphQL:

```graphql
mutation { addRating(evaluationId: 1, verdict: A, note: "clearer") { id } }
query    { stats { total decided aWinRate counts { a b tie bothWeak } } }
```

## Tests

```bash
cargo test
```

Six tests. REST runs through `tower`'s `oneshot`, so the whole router is exercised without binding a port; GraphQL runs through `schema.execute`. Both hit an in-memory SQLite database with the real migrations applied. They cover validation (400), the not-found path (404 in REST, an error in GraphQL), and a rating flowing into the stats.

## A few choices worth noting

**One error type, one place to map it.** `AppError` is the error everywhere. Its `IntoResponse` decides the status code (`NotFound` -> 404, `Validation` -> 400, a DB error -> 500), and async-graphql's blanket conversion carries the same error into GraphQL through `?`. Handlers just return `Result<_, AppError>`.

**Shared types, two shapes on the wire.** The domain structs derive both `serde::Serialize` and async-graphql's `SimpleObject`, so REST gets snake_case (`a_win_rate`) and GraphQL gets camelCase (`aWinRate`) from the same definition. `NewEvaluation` is the input for both, validated in one method.

**Composite state via `FromRef`.** The pool and the GraphQL schema live in one `AppState`; each handler extracts just the part it needs, so REST and GraphQL share a single state value instead of two routers.

**Migrations are embedded.** `sqlx::migrate!` compiles the `migrations/` folder into the binary and applies what hasn't run yet, so deploying is one artifact with no separate migration step.

**Shutdown is graceful.** axum drains in-flight requests on SIGINT before exiting.

## Notes

SQLite out of the box, foreign keys on, so it runs with nothing else installed. The DSN comes from `EVAL_DATABASE_URL`; swap in Postgres by changing sqlx's features and the URL. Cursor pagination and per-rater identity are the next additions.
