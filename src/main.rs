use eval_rs::{app, run_migrations, store};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let url = std::env::var("EVAL_DATABASE_URL").unwrap_or_else(|_| "sqlite:eval.db".to_string());
    let addr = std::env::var("EVAL_ADDR").unwrap_or_else(|_| "0.0.0.0:8080".to_string());

    let pool = store::connect(&url, 5).await?;
    run_migrations(&pool).await?;

    let listener = tokio::net::TcpListener::bind(&addr).await?;
    println!("listening on {addr}");

    axum::serve(listener, app(pool))
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    Ok(())
}

// Resolve when the process is asked to stop, so axum can drain in-flight requests.
async fn shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await;
    println!("shutting down");
}
