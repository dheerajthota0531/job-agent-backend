use axum::{
    extract::State,
    routing::post,
    Json, Router,
};
use std::sync::Arc;
use uuid::Uuid;

use crate::api::AppState;
use crate::models::*;

pub fn scrape_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/", post(trigger_scrape))
        .route("/save", post(scrape_and_save))
}

async fn trigger_scrape(
    State(state): State<Arc<AppState>>,
    Json(req): Json<ScrapeRequest>,
) -> Json<ApiResponse<ScrapeResponse>> {
    let sources = req.sources.as_ref().map(|s| s.as_slice());
    let location = req.location.as_deref();

    match state
        .scraper
        .scrape_all(&req.keywords, location, sources)
        .await
    {
        Ok(jobs) => {
            let count = jobs.len();
            Json(ApiResponse {
                success: true,
                message: format!("Found {} jobs", count),
                data: Some(ScrapeResponse {
                    jobs_found: count,
                    jobs,
                }),
            })
        }
        Err(e) => Json(ApiResponse {
            success: false,
            message: format!("Scrape failed: {}", e),
            data: None,
        }),
    }
}

async fn scrape_and_save(
    State(state): State<Arc<AppState>>,
    Json(req): Json<ScrapeRequest>,
) -> Json<ApiResponse<ScrapeResponse>> {
    let sources = req.sources.as_ref().map(|s| s.as_slice());
    let location = req.location.as_deref();

    match state
        .scraper
        .scrape_all(&req.keywords, location, sources)
        .await
    {
        Ok(jobs) => {
            let count = jobs.len();
            let mut saved = 0;

            for job in &jobs {
                let result = sqlx::query(
                    "INSERT INTO jobs (id, title, company, location, description, url, source, \
                     salary_min, salary_max, currency, job_type, remote, skills, posted_at) \
                     VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14) \
                     ON CONFLICT DO NOTHING"
                )
                    .bind(Uuid::new_v4())
                    .bind(&job.title)
                    .bind(&job.company)
                    .bind(&job.location)
                    .bind(&job.description)
                    .bind(&job.url)
                    .bind(&job.source)
                    .bind(job.salary_min)
                    .bind(job.salary_max)
                    .bind(&job.currency)
                    .bind(&job.job_type)
                    .bind(job.remote)
                    .bind(&job.skills)
                    .bind(job.posted_at)
                    .execute(&state.db)
                    .await;

                if let Ok(r) = result {
                    if r.rows_affected() > 0 {
                        saved += 1;
                    }
                }
            }

            Json(ApiResponse {
                success: true,
                message: format!("Found {} jobs, saved {} new", count, saved),
                data: Some(ScrapeResponse {
                    jobs_found: count,
                    jobs,
                }),
            })
        }
        Err(e) => Json(ApiResponse {
            success: false,
            message: format!("Scrape failed: {}", e),
            data: None,
        }),
    }
}
