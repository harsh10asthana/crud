use axum::{extract::{Path, State}, Json, http::StatusCode};
use uuid::Uuid;

use crate::{state::AppState, model::{CreateClient, UpdateClient, ClientResponse}};

// ------------------ CREATE ------------------
pub async fn create_client(
    State(state): State<AppState>,
    Json(payload): Json<CreateClient>,
) -> Result<Json<ClientResponse>, (StatusCode, String)> {

    let id = Uuid::new_v4();

    let query = r#"
        INSERT INTO clients (id, name, profession, age)
        VALUES ($1, $2, $3, $4)
    "#;

    sqlx::query(query)
        .bind(id)
        .bind(&payload.name)
        .bind(&payload.profession)
        .bind(payload.age)
        .execute(&state.pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(ClientResponse {
        id,
        name: payload.name,
        profession: payload.profession,
        age: payload.age,
    }))
}

// ------------------ READ ALL ------------------
pub async fn get_clients(
    State(state): State<AppState>,
) -> Result<Json<Vec<ClientResponse>>, (StatusCode, String)> {

    let query = r#"
        SELECT id, name, profession, age FROM clients
    "#;

    let rows = sqlx::query_as::<_, ClientResponse>(query)
        .fetch_all(&state.pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(rows))
}

// ------------------ READ ONE ------------------
pub async fn get_client(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<ClientResponse>, (StatusCode, String)> {

    let query = r#"
        SELECT id, name, profession, age FROM clients WHERE id = $1
    "#;

    let row = sqlx::query_as::<_, ClientResponse>(query)
        .bind(id)
        .fetch_one(&state.pool)
        .await
        .map_err(|_| (StatusCode::NOT_FOUND, "Client not found".to_string()))?;

    Ok(Json(row))
}

// ------------------ UPDATE ------------------
pub async fn update_client(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateClient>,
) -> Result<Json<ClientResponse>, (StatusCode, String)> {

    let query = r#"
        UPDATE clients 
        SET 
            name = COALESCE($2, name),
            profession = COALESCE($3, profession),
            age = COALESCE($4, age)
        WHERE id = $1
        RETURNING id, name, profession, age
    "#;

    let row = sqlx::query_as::<_, ClientResponse>(query)
        .bind(id)
        .bind(payload.name)
        .bind(payload.profession)
        .bind(payload.age)
        .fetch_one(&state.pool)
        .await
        .map_err(|_| (StatusCode::NOT_FOUND, "Client not found".to_string()))?;

    Ok(Json(row))
}

// ------------------ DELETE ------------------
pub async fn delete_client(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, (StatusCode, String)> {

    let query = "DELETE FROM clients WHERE id = $1";

    let res = sqlx::query(query)
        .bind(id)
        .execute(&state.pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    if res.rows_affected() == 0 {
        return Err((StatusCode::NOT_FOUND, "Client not found".into()));
    }

    Ok(StatusCode::NO_CONTENT)
}
