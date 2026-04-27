use serde::Serialize;
use sqlx::FromRow;

#[derive(Debug, Serialize, FromRow)]
pub struct User {
    pub id: u64,
    pub first_name: String,
    pub last_name: String,
    pub password: String,
    pub company_id: Option<i64>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct Company {
    pub id: u64,
    pub name: String,
    pub primary_color: String,
    pub secondary_color: String,
}

#[derive(Debug, Serialize, FromRow)]
pub struct Vehicule {
    pub id: u64,
    pub model: String,
    pub purchase_date: f64,
    pub company_id: u64,
}

#[derive(Debug, Serialize, FromRow)]
pub struct VehicleAssignment {
    pub id: u64,
    pub user_id: u64,
    pub vehicule_id: u64,
    pub start_date: String,
    pub end_date: Option<String>,
    pub start_km: i64,
    pub end_km: Option<i64>,
    pub start_condition: String,
    pub end_condition: Option<String>,
    pub start_photo: Option<String>,
    pub end_photo: Option<String>,
}
