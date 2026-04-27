use axum::{extract::Extension, response::Html, Json};
use build_html::{Container, ContainerType, Html as BuildHtml, HtmlContainer, HtmlPage};
use sqlx::MySqlPool;

use crate::models::{Company, User, VehicleAssignment, Vehicule};

pub async fn index() -> Html<String> {
    let page = HtmlPage::new()
        .with_title("API Rust")
        .with_head_link("stylesheet", "/static/css/style.css")
        .with_header_attr(1, "Bienvenue sur l'API", [("class", "mon-titre")])
        .with_container(
            Container::new(ContainerType::UnorderedList)
                .with_link_attr("/users", "Liste des utilisateurs", [("class", "lien-liste")])
                .with_link_attr("/names", "Liste des noms", [("class", "lien-liste")])
                .with_link_attr("/vehicule", "Liste des véhicules", [("class", "lien-liste")])
                .with_link_attr("/companies", "Liste des entreprises", [("class", "lien-liste")])
                .with_link_attr("/locations", "Liste des locations", [("class", "lien-liste")]),
        )
        .to_html_string();

    Html(page)
}

pub async fn get_users(
    Extension(pool): Extension<MySqlPool>,
) -> Result<Json<Vec<User>>, (axum::http::StatusCode, String)> {
    let users = sqlx::query_as::<_, User>("SELECT * FROM `user`")
        .fetch_all(&pool)
        .await
        .map_err(|e| (axum::http::StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(users))
}

pub async fn get_list_name_user(
    Extension(pool): Extension<MySqlPool>,
) -> Result<Json<Vec<String>>, (axum::http::StatusCode, String)> {
    let names =
        sqlx::query_scalar::<_, String>("SELECT CONCAT(first_name, ' ', last_name) FROM users")
            .fetch_all(&pool)
            .await
            .map_err(|e| (axum::http::StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(names))
}

pub async fn get_vehicule(
    Extension(pool): Extension<MySqlPool>,
) -> Result<Json<Vec<Vehicule>>, (axum::http::StatusCode, String)> {
    let vehicules = sqlx::query_as::<_, Vehicule>("SELECT * FROM `vehicule`")
        .fetch_all(&pool)
        .await
        .map_err(|e| (axum::http::StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(vehicules))
}

pub async fn get_company(
    Extension(pool): Extension<MySqlPool>,
) -> Result<Json<Vec<Company>>, (axum::http::StatusCode, String)> {
    let companies = sqlx::query_as::<_, Company>("SELECT * FROM `company`")
        .fetch_all(&pool)
        .await
        .map_err(|e| (axum::http::StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(companies))
}

pub async fn get_all_location(
    Extension(pool): Extension<MySqlPool>,
) -> Result<Json<Vec<VehicleAssignment>>, (axum::http::StatusCode, String)> {
    let vehicle_assignments =
        sqlx::query_as::<_, VehicleAssignment>("SELECT * FROM vehicle_assignment")
            .fetch_all(&pool)
            .await
            .map_err(|e| (axum::http::StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(vehicle_assignments))
}
