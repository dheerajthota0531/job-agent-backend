use async_trait::async_trait;
use crate::models::ScrapedJob;
use crate::scraper::extract_skills;
use super::JobScraper;
use reqwest::Client;
use serde::Deserialize;
use chrono::Utc;

#[derive(Deserialize)]
struct AdzunaResponse {
    results: Vec<AdzunaJob>,
}

#[derive(Deserialize)]
struct AdzunaJob {
    title: String,
    company: AdzunaCompany,
    location: Option<AdzunaLocation>,
    description: String,
    redirect_url: Option<String>,
    salary_min: Option<f64>,
    salary_max: Option<f64>,
    salary_currency: Option<String>,
    contract_type: Option<String>,
    created: Option<String>,
}

#[derive(Deserialize)]
struct AdzunaCompany {
    display_name: String,
}

#[derive(Deserialize)]
struct AdzunaLocation {
    display_name: Option<String>,
}

pub struct AdzunaScraper {
    client: Client,
    app_id: String,
    app_key: String,
}

impl AdzunaScraper {
    pub fn new(app_id: String, app_key: String) -> Self {
        Self {
            client: Client::new(),
            app_id,
            app_key,
        }
    }
}

#[async_trait]
impl JobScraper for AdzunaScraper {
    fn name(&self) -> &'static str {
        "adzuna"
    }

    async fn scrape(&self, keywords: &str, location: Option<&str>) -> anyhow::Result<Vec<ScrapedJob>> {
        let country = "gb";
        let mut url = format!(
            "https://api.adzuna.com/v1/api/jobs/{}/search/1?app_id={}&app_key={}&results_per_page=50&what={}",
            country, self.app_id, self.app_key, keywords
        );

        if let Some(loc) = location {
            url.push_str(&format!("&where={}", loc));
        }

        let resp = self.client.get(&url).send().await?;
        let data: AdzunaResponse = resp.json().await?;

        let jobs = data.results.into_iter().map(|j| {
            let remote = j.contract_type.as_deref() == Some("remote")
                || j.title.to_lowercase().contains("remote");

            let skills = extract_skills(&j.title, &j.description);

            let posted_at = j.created.and_then(|c| {
                chrono::DateTime::parse_from_rfc3339(&c).ok().map(|dt| dt.with_timezone(&Utc))
            });

            ScrapedJob {
                title: j.title,
                company: j.company.display_name,
                location: j.location.and_then(|l| l.display_name),
                description: j.description,
                url: j.redirect_url,
                source: "adzuna".to_string(),
                salary_min: j.salary_min.map(|s| s as i64),
                salary_max: j.salary_max.map(|s| s as i64),
                currency: j.salary_currency,
                job_type: j.contract_type,
                remote,
                skills,
                posted_at,
            }
        }).collect();

        Ok(jobs)
    }
}


