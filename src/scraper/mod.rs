mod adzuna;
mod rss;
mod generic;
mod utils;

pub use adzuna::AdzunaScraper;
pub use rss::RssScraper;
pub use generic::GenericScraper;
pub use utils::extract_skills;

use crate::models::ScrapedJob;
use async_trait::async_trait;

#[async_trait]
pub trait JobScraper: Send + Sync {
    fn name(&self) -> &'static str;
    async fn scrape(&self, keywords: &str, location: Option<&str>) -> anyhow::Result<Vec<ScrapedJob>>;
}

pub struct ScraperEngine {
    scrapers: Vec<Box<dyn JobScraper>>,
}

impl ScraperEngine {
    pub fn new() -> Self {
        Self { scrapers: Vec::new() }
    }

    pub fn register(&mut self, scraper: Box<dyn JobScraper>) {
        self.scrapers.push(scraper);
    }

    pub async fn scrape_all(
        &self,
        keywords: &str,
        location: Option<&str>,
        sources: Option<&[String]>,
    ) -> anyhow::Result<Vec<ScrapedJob>> {
        let mut all_jobs = Vec::new();
        let mut handles = Vec::new();

        for scraper in &self.scrapers {
            if let Some(sources) = sources {
                let name = scraper.name();
                if !sources.iter().any(|s| s == name) {
                    continue;
                }
            }
            handles.push(scraper.scrape(keywords, location));
        }

        for handle in handles {
            match handle.await {
                Ok(jobs) => all_jobs.extend(jobs),
                Err(e) => tracing::warn!("Scraper error: {}", e),
            }
        }

        Ok(all_jobs)
    }
}
