use async_trait::async_trait;
use crate::models::ScrapedJob;
use crate::scraper::extract_skills;
use super::JobScraper;
use reqwest::Client;
use scraper::{Html, Selector};

pub struct RssScraper {
    client: Client,
    feeds: Vec<&'static str>,
}

impl RssScraper {
    pub fn new() -> Self {
        let feeds = vec![
            "https://remoteok.com/remote-dev-jobs.rss",
            "https://weworkremotely.com/categories/remote-programming-jobs.rss",
            "https://stackoverflow.com/jobs/feed?remote=true&q=rust",
        ];
        Self {
            client: Client::new(),
            feeds,
        }
    }
}

#[async_trait]
impl JobScraper for RssScraper {
    fn name(&self) -> &'static str {
        "rss"
    }

    async fn scrape(&self, keywords: &str, _location: Option<&str>) -> anyhow::Result<Vec<ScrapedJob>> {
        let mut jobs = Vec::new();

        for feed_url in &self.feeds {
            if let Ok(jobs_from_feed) = self.parse_feed(feed_url, keywords).await {
                jobs.extend(jobs_from_feed);
            }
        }

        Ok(jobs)
    }
}

impl RssScraper {
    async fn parse_feed(&self, url: &str, keywords: &str) -> anyhow::Result<Vec<ScrapedJob>> {
        let resp = self.client.get(url).send().await?.text().await?;
        let document = Html::parse_document(&resp);
        let item_sel = Selector::parse("item").unwrap();
        let title_sel = Selector::parse("title").unwrap();
        let desc_sel = Selector::parse("description").unwrap();
        let link_sel = Selector::parse("link").unwrap();

        let kw_lower = keywords.to_lowercase();
        let mut results = Vec::new();

        for item in document.select(&item_sel) {
            let title = item.select(&title_sel)
                .next()
                .and_then(|e| e.text().next())
                .unwrap_or("")
                .to_string();

            if !title.to_lowercase().contains(&kw_lower) {
                continue;
            }

            let description = item.select(&desc_sel)
                .next()
                .and_then(|e| e.text().next())
                .unwrap_or("")
                .to_string();

            let url = item.select(&link_sel)
                .next()
                .and_then(|e| e.text().next())
                .map(|s| s.to_string());

            let remote = title.to_lowercase().contains("remote");
            let skills = extract_skills(&title, &description);

            results.push(ScrapedJob {
                title,
                company: "Unknown".to_string(),
                location: None,
                description,
                url,
                source: "rss".to_string(),
                salary_min: None,
                salary_max: None,
                currency: None,
                job_type: None,
                remote,
                skills,
                posted_at: None,
            });
        }

        Ok(results)
    }
}
