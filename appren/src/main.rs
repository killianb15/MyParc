mod db;
mod handlers;
mod models;

use axum::{routing::get, Router};
use std::net::SocketAddr;
use tower_http::cors::{Any, CorsLayer};
use tower_http::services::ServeDir;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();
    db::check_file_env();

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let pool = db::connect_to_database();

    let app = Router::new()
        .route("/", get(handlers::index))
        .route("/users", get(handlers::get_users))
        .route("/names", get(handlers::get_list_name_user))
        .route("/vehicule", get(handlers::get_vehicule))
        .route("/companies", get(handlers::get_company))
        .route("/locations", get(handlers::get_all_location))
        .nest_service("/static", ServeDir::new("static"))
        .layer(cors)
        .layer(axum::extract::Extension(pool));

    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    tracing::info!("listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
