mod jobs;
mod users;
mod scrape;
mod ai_routes;

pub use jobs::jobs_routes;
pub use users::users_routes;
pub use scrape::scrape_routes;
pub use ai_routes::ai_routes;

use axum::Router;
use std::sync::Arc;
use sqlx::PgPool;
use crate::scraper::ScraperEngine;
use crate::ai::AiService;

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub scraper: Arc<ScraperEngine>,
    pub ai: Arc<AiService>,
}

pub fn create_router(state: Arc<AppState>) -> Router<()> {
    Router::new()
        .nest("/api/jobs", jobs_routes())
        .nest("/api/users", users_routes())
        .nest("/api/scrape", scrape_routes())
        .nest("/api/ai", ai_routes())
        .with_state(state)
}
