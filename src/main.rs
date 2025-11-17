mod state;
mod model;
mod controller;

use axum::{Router, routing::{post, get, put, delete}};
use sqlx::PgPool;

use crate::controller::{
    create_client, get_clients, get_client, update_client, delete_client
};

use dotenv::dotenv;
use std::env;
use state::AppState;

#[tokio::main]
async fn main() {
    dotenv().ok();

    let db_url = env::var("DATABASE_URL").expect("DATABASE_URL not set");
    let pool = PgPool::connect(&db_url)
        .await
        .expect("Failed to connect to DB");

    let state = AppState { pool };

    let app = Router::new()
        .route("/clients", post(create_client).get(get_clients))
        .route("/clients/id", get(get_client))
        .route("/clients/id",put(update_client))
        .route("/clients/id",delete(delete_client))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:7000")
        .await
        .unwrap();

    println!("Server running at http://localhost:7000");
    axum::serve(listener, app).await.unwrap();
}
