mod routes;
mod state;

use axum::Router;
use job_database::Database;
use tracing_subscriber::EnvFilter;

use state::AppState;

#[tokio::main]
async fn main() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));

    tracing_subscriber::fmt().with_env_filter(filter).init();

    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");

    let database = Database::connect(&database_url)
        .await
        .expect("Failed to connect to PostgreSQL");

    database
        .migrate()
        .await
        .expect("Failed to run database migrations");

    tracing::info!("Database connected and migrations applied");

    let state = AppState::new(database);

    let app = Router::new()
        .merge(routes::health_routes())
        .merge(routes::job_routes())
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .expect("Failed to bind TCP listener");

    tracing::info!("API listening on http://localhost:3000");

    axum::serve(listener, app)
        .await
        .expect("Failed to start HTTP server");
}
