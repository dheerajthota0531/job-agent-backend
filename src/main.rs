mod api;
mod ai;
mod db;
mod models;
mod scraper;

use std::sync::Arc;
use tower_http::cors::{CorsLayer, Any};
use tracing_subscriber::EnvFilter;

use api::AppState;
use scraper::{ScraperEngine, AdzunaScraper, RssScraper, GenericScraper};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "jobagent_backend=info".into()))
        .init();

    dotenvy::dotenv().ok();

    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://jobagent:jobagent@localhost:5432/jobagent".to_string());

    let ollama_url = std::env::var("OLLAMA_URL")
        .unwrap_or_else(|_| "http://localhost:11434".to_string());
    let ollama_model = std::env::var("OLLAMA_MODEL")
        .unwrap_or_else(|_| "gemma3:12b".to_string());

    let adzuna_app_id = std::env::var("ADZUNA_APP_ID").ok();
    let adzuna_app_key = std::env::var("ADZUNA_APP_KEY").ok();

    // Initialize database
    let pool = db::init_pool(&database_url).await?;
    db::run_migrations(&pool).await?;

    // Build scraper engine
    let mut engine = ScraperEngine::new();

    if let (Some(id), Some(key)) = (adzuna_app_id, adzuna_app_key) {
        engine.register(Box::new(AdzunaScraper::new(id, key)));
        tracing::info!("Registered Adzuna scraper");
    }

    engine.register(Box::new(RssScraper::new()));
    engine.register(Box::new(GenericScraper::new()));
    tracing::info!("Registered RSS and Generic scrapers");

    // Initialize AI service (local Ollama with gemma3)
    let ai_service = ai::AiService::new(ollama_url, ollama_model);

    // Build app state
    let state = Arc::new(AppState {
        db: pool,
        scraper: Arc::new(engine),
        ai: Arc::new(ai_service),
    });

    // Build router
    let app = api::create_router(state)
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods(Any)
                .allow_headers(Any),
        )
        .into_make_service();

    let port = std::env::var("PORT").unwrap_or_else(|_| "3001".to_string());
    let addr = format!("0.0.0.0:{}", port);
    tracing::info!("Starting server on {}", addr);

    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
