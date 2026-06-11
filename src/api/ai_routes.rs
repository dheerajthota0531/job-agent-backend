use axum::{
    extract::State,
    routing::post,
    Json, Router,
};
use std::sync::Arc;

use crate::api::AppState;
use crate::models::{
    ApiResponse, CoverLetterRequest, CoverLetterResponse,
    ExtractSkillsRequest, ExtractSkillsResponse,
    ResumeFeedbackRequest, ResumeFeedbackResponse,
    Job,
};

pub fn ai_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/cover-letter", post(generate_cover_letter))
        .route("/resume-feedback", post(generate_resume_feedback))
        .route("/extract-skills", post(extract_skills_from_resume))
}

async fn extract_skills_from_resume(
    State(state): State<Arc<AppState>>,
    Json(req): Json<ExtractSkillsRequest>,
) -> Json<ApiResponse<ExtractSkillsResponse>> {
    match state.ai.extract_skills(req).await {
        Ok(response) => Json(ApiResponse {
            success: true,
            message: "Skills extracted".to_string(),
            data: Some(response),
        }),
        Err(e) => Json(ApiResponse {
            success: false,
            message: format!("Skill extraction failed: {}", e),
            data: None,
        }),
    }
}

async fn generate_cover_letter(
    State(state): State<Arc<AppState>>,
    Json(req): Json<CoverLetterRequest>,
) -> Json<ApiResponse<CoverLetterResponse>> {
    let job = sqlx::query_as::<_, Job>("SELECT * FROM jobs WHERE id = $1")
        .bind(req.job_id)
        .fetch_optional(&state.db)
        .await;

    match job {
        Ok(Some(job)) => {
            match state
                .ai
                .generate_cover_letter(req, &job.title, &job.company, &job.description)
                .await
            {
                Ok(response) => Json(ApiResponse {
                    success: true,
                    message: "Cover letter generated".to_string(),
                    data: Some(response),
                }),
                Err(e) => Json(ApiResponse {
                    success: false,
                    message: format!("AI generation failed: {}", e),
                    data: None,
                }),
            }
        }
        Ok(None) => Json(ApiResponse {
            success: false,
            message: "Job not found".to_string(),
            data: None,
        }),
        Err(e) => Json(ApiResponse {
            success: false,
            message: format!("Database error: {}", e),
            data: None,
        }),
    }
}

async fn generate_resume_feedback(
    State(state): State<Arc<AppState>>,
    Json(req): Json<ResumeFeedbackRequest>,
) -> Json<ApiResponse<ResumeFeedbackResponse>> {
    let job = sqlx::query_as::<_, Job>("SELECT * FROM jobs WHERE id = $1")
        .bind(req.job_id)
        .fetch_optional(&state.db)
        .await;

    match job {
        Ok(Some(job)) => {
            match state
                .ai
                .analyze_resume(req, &job.title, &job.company, &job.description)
                .await
            {
                Ok(response) => Json(ApiResponse {
                    success: true,
                    message: "Resume analysis complete".to_string(),
                    data: Some(response),
                }),
                Err(e) => Json(ApiResponse {
                    success: false,
                    message: format!("AI analysis failed: {}", e),
                    data: None,
                }),
            }
        }
        Ok(None) => Json(ApiResponse {
            success: false,
            message: "Job not found".to_string(),
            data: None,
        }),
        Err(e) => Json(ApiResponse {
            success: false,
            message: format!("Database error: {}", e),
            data: None,
        }),
    }
}
