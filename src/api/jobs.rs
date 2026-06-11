use axum::{
    extract::{Path, Query, State},
    routing::{get, post},
    Json, Router,
};
use sqlx::Row;
use std::sync::Arc;
use uuid::Uuid;

use crate::api::AppState;
use crate::models::*;

pub fn jobs_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/", get(list_jobs))
        .route("/search", get(search_jobs))
        .route("/:id", get(get_job))
        .route("/", post(create_job))
}

async fn list_jobs(
    State(state): State<Arc<AppState>>,
    Query(params): Query<JobSearchParams>,
) -> Json<ApiResponse<PaginatedResponse<Job>>> {
    let page = params.page.unwrap_or(1).max(1);
    let per_page = params.per_page.unwrap_or(20).clamp(1, 100);
    let offset = (page - 1) * per_page;

    let mut conditions: Vec<String> = Vec::new();
    // Only collect user-supplied string values that need escaping
    let mut string_params: Vec<String> = Vec::new();

    if let Some(ref q) = params.query {
        let idx = string_params.len() + 1;
        conditions.push(format!(
            "(title ILIKE ${idx} OR description ILIKE ${idx} OR company ILIKE ${idx})",
            idx = idx
        ));
        string_params.push(format!("%{}%", q));
    }
    if let Some(ref loc) = params.location {
        conditions.push(format!("location ILIKE ${}", string_params.len() + 1));
        string_params.push(format!("%{}%", loc));
    }
    if let Some(remote) = params.remote {
        conditions.push(format!("remote = {}", if remote { "true" } else { "false" }));
    }
    if let Some(ref skills) = params.skills {
        let skill_list: Vec<String> = skills.split(',')
            .map(|s| format!("'{}'", s.trim().replace("'", "''")))
            .collect();
        conditions.push(format!("skills @> ARRAY[{}]::text[]", skill_list.join(",")));
    }
    if let Some(min) = params.salary_min {
        conditions.push(format!("salary_max >= {}", min));
    }
    if let Some(ref src) = params.source {
        conditions.push(format!("source = ${}", string_params.len() + 1));
        string_params.push(src.clone());
    }
    if let Some(ref jt) = params.job_type {
        conditions.push(format!("job_type ILIKE ${}", string_params.len() + 1));
        string_params.push(format!("%{}%", jt));
    }

    let where_clause = if conditions.is_empty() {
        String::new()
    } else {
        format!("WHERE {}", conditions.join(" AND "))
    };

    // Build final SQL by replacing $N placeholders with escaped string literals
    let count_sql = interpolate(&format!("SELECT COUNT(*) FROM jobs {}", where_clause), &string_params);
    let query_sql = interpolate(
        &format!(
            "SELECT id, title, company, location, description, url, source, \
             salary_min, salary_max, currency, job_type, remote, skills, posted_at, created_at, updated_at \
             FROM jobs {} ORDER BY posted_at DESC NULLS LAST, created_at DESC LIMIT {} OFFSET {}",
            where_clause, per_page, offset
        ),
        &string_params,
    );

    let total: i64 = sqlx::query_scalar(&count_sql)
        .fetch_one(&state.db)
        .await
        .unwrap_or(0);

    let rows = sqlx::query(&query_sql)
        .fetch_all(&state.db)
        .await
        .unwrap_or_default();

    let jobs: Vec<Job> = rows.iter().map(|row| {
        Job {
            id: row.get("id"),
            title: row.get("title"),
            company: row.get("company"),
            location: row.get("location"),
            description: row.get("description"),
            url: row.get("url"),
            source: row.get("source"),
            salary_min: row.get("salary_min"),
            salary_max: row.get("salary_max"),
            currency: row.get("currency"),
            job_type: row.get("job_type"),
            remote: row.get("remote"),
            skills: row.get("skills"),
            posted_at: row.get("posted_at"),
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
        }
    }).collect();

    let total_pages = (total as f64 / per_page as f64).ceil() as i64;

    Json(ApiResponse {
        success: true,
        message: format!("Found {} jobs", jobs.len()),
        data: Some(PaginatedResponse {
            data: jobs,
            total,
            page,
            per_page,
            total_pages,
        }),
    })
}

fn interpolate(sql: &str, params: &[String]) -> String {
    let mut result = sql.to_string();
    for (i, param) in params.iter().enumerate() {
        let placeholder = format!("${}", i + 1);
        let escaped = param.replace("'", "''");
        result = result.replace(&placeholder, &format!("'{}'", escaped));
    }
    result
}

async fn search_jobs(
    State(state): State<Arc<AppState>>,
    Query(params): Query<JobSearchParams>,
) -> Json<ApiResponse<PaginatedResponse<Job>>> {
    list_jobs(State(state), Query(params)).await
}

async fn get_job(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> Json<ApiResponse<Job>> {
    let job = sqlx::query_as::<_, Job>("SELECT * FROM jobs WHERE id = $1")
        .bind(id)
        .fetch_optional(&state.db)
        .await;

    match job {
        Ok(Some(job)) => Json(ApiResponse {
            success: true,
            message: "Job found".to_string(),
            data: Some(job),
        }),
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

async fn create_job(
    State(state): State<Arc<AppState>>,
    Json(req): Json<CreateJobRequest>,
) -> Json<ApiResponse<Job>> {
    let id = Uuid::new_v4();
    let skills = req.skills.unwrap_or_default();
    let remote = req.remote.unwrap_or(false);

    let result = sqlx::query_as::<_, Job>(
        "INSERT INTO jobs (id, title, company, location, description, url, source, \
         salary_min, salary_max, currency, job_type, remote, skills, posted_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14) \
         ON CONFLICT (title, company, source) DO UPDATE SET \
         description = EXCLUDED.description, salary_min = EXCLUDED.salary_min, \
         salary_max = EXCLUDED.salary_max, posted_at = EXCLUDED.posted_at \
         RETURNING *"
    )
        .bind(id)
        .bind(&req.title)
        .bind(&req.company)
        .bind(&req.location)
        .bind(&req.description)
        .bind(&req.url)
        .bind(&req.source)
        .bind(req.salary_min)
        .bind(req.salary_max)
        .bind(&req.currency)
        .bind(&req.job_type)
        .bind(remote)
        .bind(&skills)
        .bind(req.posted_at)
        .fetch_one(&state.db)
        .await;

    match result {
        Ok(job) => Json(ApiResponse {
            success: true,
            message: "Job created".to_string(),
            data: Some(job),
        }),
        Err(e) => Json(ApiResponse {
            success: false,
            message: format!("Failed to create job: {}", e),
            data: None,
        }),
    }
}
