use sqlx::{mysql::MySqlPoolOptions, MySqlPool};
use std::env;

pub fn connect_to_database() -> MySqlPool {
    let database_url = env::var("DATABASE_URL")
        .expect("DATABASE_URL must be set in .env file");

    MySqlPoolOptions::new()
        .max_connections(5)
        .connect_lazy(&database_url)
        .expect("Failed to connect to the database")
}

pub fn check_file_env() {
    if std::path::Path::new(".env.local").exists() {
        dotenvy::from_filename(".env.local").ok();
    } else {
        eprintln!("Warning: .env.local file not found. Please create it with the DATABASE_URL variable.");
    }
}
