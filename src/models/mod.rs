use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, FromRow, Clone)]
pub struct Job {
    pub id: Uuid,
    pub title: String,
    pub company: String,
    pub location: Option<String>,
    pub description: String,
    pub url: Option<String>,
    pub source: String,
    pub salary_min: Option<i64>,
    pub salary_max: Option<i64>,
    pub currency: Option<String>,
    pub job_type: Option<String>,
    pub remote: bool,
    pub skills: Vec<String>,
    pub posted_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateJobRequest {
    pub title: String,
    pub company: String,
    pub location: Option<String>,
    pub description: String,
    pub url: Option<String>,
    pub source: String,
    pub salary_min: Option<i64>,
    pub salary_max: Option<i64>,
    pub currency: Option<String>,
    pub job_type: Option<String>,
    pub remote: Option<bool>,
    pub skills: Option<Vec<String>>,
    pub posted_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct JobSearchParams {
    pub query: Option<String>,
    pub location: Option<String>,
    pub remote: Option<bool>,
    pub skills: Option<String>,
    pub source: Option<String>,
    pub salary_min: Option<i64>,
    pub job_type: Option<String>,
    pub page: Option<i64>,
    pub per_page: Option<i64>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PaginatedResponse<T> {
    pub data: Vec<T>,
    pub total: i64,
    pub page: i64,
    pub per_page: i64,
    pub total_pages: i64,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct UserProfile {
    pub id: Uuid,
    pub full_name: String,
    pub email: String,
    pub skills: Vec<String>,
    pub experience_years: Option<i32>,
    pub resume_text: Option<String>,
    pub preferred_location: Option<String>,
    pub preferred_remote: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateUserRequest {
    pub full_name: String,
    pub email: String,
    pub skills: Vec<String>,
    pub experience_years: Option<i32>,
    pub resume_text: Option<String>,
    pub preferred_location: Option<String>,
    pub preferred_remote: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CoverLetterRequest {
    pub job_id: Uuid,
    pub resume_text: String,
    pub tone: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CoverLetterResponse {
    pub cover_letter: String,
    pub job_title: String,
    pub company: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ResumeFeedbackRequest {
    pub job_id: Uuid,
    pub resume_text: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ResumeFeedbackResponse {
    pub corrections: Vec<String>,
    pub suggestions: Vec<String>,
    pub score: u8,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ScrapedJob {
    pub title: String,
    pub company: String,
    pub location: Option<String>,
    pub description: String,
    pub url: Option<String>,
    pub source: String,
    pub salary_min: Option<i64>,
    pub salary_max: Option<i64>,
    pub currency: Option<String>,
    pub job_type: Option<String>,
    pub remote: bool,
    pub skills: Vec<String>,
    pub posted_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ScrapeRequest {
    pub keywords: String,
    pub location: Option<String>,
    pub remote: Option<bool>,
    pub sources: Option<Vec<String>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ScrapeResponse {
    pub jobs_found: usize,
    pub jobs: Vec<ScrapedJob>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ExtractSkillsRequest {
    pub resume_text: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ExtractSkillsResponse {
    pub skills: Vec<String>,
    pub suggested_keywords: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub message: String,
    pub data: Option<T>,
}
