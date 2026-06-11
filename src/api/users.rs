use axum::{
    extract::State,
    routing::{get, post},
    Json, Router,
};
use std::sync::Arc;
use uuid::Uuid;

use crate::api::AppState;
use crate::models::*;

pub fn users_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/", post(create_user))
        .route("/:id", get(get_user))
}

async fn create_user(
    State(state): State<Arc<AppState>>,
    Json(req): Json<CreateUserRequest>,
) -> Json<ApiResponse<UserProfile>> {
    let id = Uuid::new_v4();

    let result = sqlx::query_as::<_, UserProfile>(
        "INSERT INTO users (id, full_name, email, skills, experience_years, \
         resume_text, preferred_location, preferred_remote) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8) RETURNING *"
    )
        .bind(id)
        .bind(&req.full_name)
        .bind(&req.email)
        .bind(&req.skills)
        .bind(req.experience_years)
        .bind(&req.resume_text)
        .bind(&req.preferred_location)
        .bind(req.preferred_remote.unwrap_or(true))
        .fetch_one(&state.db)
        .await;

    match result {
        Ok(user) => Json(ApiResponse {
            success: true,
            message: "User created".to_string(),
            data: Some(user),
        }),
        Err(e) => Json(ApiResponse {
            success: false,
            message: format!("Failed to create user: {}", e),
            data: None,
        }),
    }
}

async fn get_user(
    State(state): State<Arc<AppState>>,
    axum::extract::Path(id): axum::extract::Path<Uuid>,
) -> Json<ApiResponse<UserProfile>> {
    let user = sqlx::query_as::<_, UserProfile>("SELECT * FROM users WHERE id = $1")
        .bind(id)
        .fetch_optional(&state.db)
        .await;

    match user {
        Ok(Some(user)) => Json(ApiResponse {
            success: true,
            message: "User found".to_string(),
            data: Some(user),
        }),
        Ok(None) => Json(ApiResponse {
            success: false,
            message: "User not found".to_string(),
            data: None,
        }),
        Err(e) => Json(ApiResponse {
            success: false,
            message: format!("Database error: {}", e),
            data: None,
        }),
    }
}
