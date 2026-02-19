use axum::{extract::Extension, response::Html, routing::get, Json, Router};
use serde::Serialize;
use sqlx::{FromRow, mysql::MySqlPoolOptions, MySqlPool};
use std::env;
use std::net::SocketAddr;
use build_html::{Html as BuildHtml,HtmlPage, HtmlContainer, Container, ContainerType};
use tower_http::services::ServeDir;
use tower_http::cors::{CorsLayer, Any};

#[derive(Debug, Serialize, FromRow)]
struct User {
    id: u64,
    first_name: String,
    last_name: String,
    password: String,
    company_id: Option<i64>,
}
#[derive(Debug, Serialize, FromRow)]
struct Company
{
    id: u64,
    name: String,
    primary_color: String,
    secondary_color: String,
}
#[derive(Debug, Serialize, FromRow)]
struct Vehicule {
    id: u64,
    model: String,
    purchase_date: f64,
    company_id: u64,
}
#[derive(Debug, Serialize, FromRow)]
struct VehicleAssignment {
    id: u64,
    user_id: u64,
    vehicule_id: u64,
    start_date: String,
    end_date: Option<String>,
    start_km: i64,
    end_km: Option<i64>,
    start_condition: String,
    end_condition: Option<String>,
    start_photo: Option<String>,
    end_photo: Option<String>,
}

/* Fonction pour les routes */
async fn get_users(Extension(pool): Extension<MySqlPool>) -> Result<Json<Vec<User>>, (axum::http::StatusCode, String)> {
    let users = sqlx::query_as::<_, User>("SELECT * FROM `user`")
        .fetch_all(&pool)
        .await
        .map_err(|e| (axum::http::StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(users))
}

async fn get_vehicule(Extension(pool): Extension<MySqlPool>) -> Result<Json<Vec<Vehicule>>, (axum::http::StatusCode, String)> {
    let vehicules = sqlx::query_as::<_, Vehicule>("SELECT * FROM `vehicule`")
        .fetch_all(&pool)
        .await
        .map_err(|e| (axum::http::StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(vehicules))
}
async fn get_company(Extension(pool): Extension<MySqlPool>) -> Result<Json<Vec<Company>>, (axum::http::StatusCode, String)> {
    let companies = sqlx::query_as::<_, Company>("SELECT * FROM `company`")
        .fetch_all(&pool)
        .await
        .map_err(|e| (axum::http::StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(companies))
}
async fn get_list_name_user(Extension(pool): Extension<MySqlPool>) -> Result<Json<Vec<String>>, (axum::http::StatusCode, String)> {
let names = sqlx::query_scalar::<_, String>("SELECT CONCAT(first_name, ' ', last_name) FROM users")
        .fetch_all(&pool)
        .await
        .map_err(|e| (axum::http::StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(names))
}

async fn get_all_location(Extension(pool): Extension<MySqlPool>) -> Result<Json<Vec<VehicleAssignment>>, (axum::http::StatusCode, String)> {
    let vehicle_assignments = sqlx::query_as::<_, VehicleAssignment>("SELECT * FROM vehicle_assignment")
        .fetch_all(&pool)
        .await
        .map_err(|e| (axum::http::StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(vehicle_assignments))
}

/* Fonction connexion BDD */
fn connect_to_database() -> MySqlPool {
    let database_url = env::var("DATABASE_URL")
        .expect("DATABASE_URL must be set in .env file");
    
    MySqlPoolOptions::new()
        .max_connections(5)
        .connect_lazy(&database_url)
        .expect("Failed to connect to the database")
}

fn check_file_env() {
    if std::path::Path::new(".env.local").exists() {
        dotenvy::from_filename(".env.local").ok();
    } else {
        eprintln!("Warning: .env.local file not found. Please create it with the DATABASE_URL variable.");
    }
}


async fn index() -> Html<String> {
    let page = HtmlPage::new()
        .with_title("API Rust")
        .with_head_link("stylesheet", "/static/css/style.css")  // Utiliser with_head_link
        .with_header_attr(1, "Bienvenue sur l'API", [("class", "mon-titre")])
        .with_container(
            Container::new(ContainerType::UnorderedList)
                .with_link_attr("/users", "Liste des utilisateurs", [("class", "lien-liste")])
                .with_link_attr("/names", "Liste des noms", [("class", "lien-liste")])
                .with_link_attr("/vehicule", "Liste des véhicules", [("class", "lien-liste")])
                .with_link_attr("/companies", "Liste des entreprises", [("class", "lien-liste")])
                .with_link_attr("/locations", "Liste des locations", [("class", "lien-liste")])
        )
        .to_html_string();
    
    Html(page)
}

/* Routes API */
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();
    check_file_env();
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);
    let pool = connect_to_database();
    
    let app = Router::new()
        .route("/", get(index))
        .route("/users", get(get_users))
        .route("/names", get(get_list_name_user))
        .route("/vehicule", get(get_vehicule))
        .route("/companies", get(get_company))
        .route("/locations", get(get_all_location))
        .nest_service("/static", ServeDir::new("static"))  // Servir les fichiers statiques
        .layer(cors)                // <-- ajoute ça
        .layer(Extension(pool));
    
    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    tracing::info!("listening on {}", addr);
    
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    
    Ok(())
}