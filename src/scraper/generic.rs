use async_trait::async_trait;
use crate::models::ScrapedJob;
use super::JobScraper;
use reqwest::Client;
use scraper::{Html, Selector};

pub struct GenericScraper {
    client: Client,
}

impl GenericScraper {
    pub fn new() -> Self {
        Self {
            client: Client::builder()
                .user_agent("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) JobAgent/1.0")
                .build()
                .unwrap(),
        }
    }

    async fn scrape_board(&self, url: &str, title_sel: &str, company_sel: &str,
                           desc_sel: &str, link_sel: &str, location_sel: Option<&str>,
                           keywords: &str) -> anyhow::Result<Vec<ScrapedJob>> {
        let resp = self.client.get(url).send().await?.text().await?;
        let document = Html::parse_document(&resp);

        let title_s = Selector::parse(title_sel).map_err(|e| anyhow::anyhow!("{}", e))?;
        let company_s = Selector::parse(company_sel).map_err(|e| anyhow::anyhow!("{}", e))?;
        let desc_s = Selector::parse(desc_sel).map_err(|e| anyhow::anyhow!("{}", e))?;
        let link_s = Selector::parse(link_sel).map_err(|e| anyhow::anyhow!("{}", e))?;
        let location_s = location_sel.and_then(|s| Selector::parse(s).ok());

        let kw_lower = keywords.to_lowercase();
        let mut jobs = Vec::new();

        let titles: Vec<String> = document.select(&title_s).filter_map(|e| e.text().next()).map(|s| s.to_string()).collect();
        let companies: Vec<String> = document.select(&company_s).filter_map(|e| e.text().next()).map(|s| s.to_string()).collect();
        let descs: Vec<String> = document.select(&desc_s).filter_map(|e| e.text().next()).map(|s| s.to_string()).collect();
        let links: Vec<String> = document.select(&link_s).filter_map(|e| e.attr("href")).map(|s| s.to_string()).collect();
        let locations: Vec<String> = location_s.map(|sel|
            document.select(&sel).filter_map(|e| e.text().next()).map(|s| s.to_string()).collect()
        ).unwrap_or_default();

        let count = titles.len().min(companies.len()).min(descs.len()).min(links.len());

        for i in 0..count {
            let title = &titles[i];
            if !title.to_lowercase().contains(&kw_lower) {
                continue;
            }

            let remote = title.to_lowercase().contains("remote");
            let skills = crate::scraper::extract_skills(title, &descs[i]);

            jobs.push(ScrapedJob {
                title: title.clone(),
                company: companies.get(i).cloned().unwrap_or_default(),
                location: locations.get(i).cloned(),
                description: descs[i].clone(),
                url: Some(links[i].clone()),
                source: "generic".to_string(),
                salary_min: None,
                salary_max: None,
                currency: None,
                job_type: None,
                remote,
                skills,
                posted_at: None,
            });
        }

        Ok(jobs)
    }
}

#[async_trait]
impl JobScraper for GenericScraper {
    fn name(&self) -> &'static str {
        "generic"
    }

    async fn scrape(&self, keywords: &str, _location: Option<&str>) -> anyhow::Result<Vec<ScrapedJob>> {
        let mut jobs = Vec::new();

        // Indeed
        let indeed_url = format!(
            "https://www.indeed.com/jobs?q={}&remote=1",
            keywords
        );
        if let Ok(j) = self.scrape_board(
            &indeed_url, "h2.jobTitle span", ".companyName",
            ".job-snippet", "a.jobTitle", Some(".companyLocation"),
            keywords
        ).await {
            jobs.extend(j);
        }

        // LinkedIn
        let linkedin_url = format!(
            "https://www.linkedin.com/jobs/search/?keywords={}&remote=1",
            keywords
        );
        if let Ok(j) = self.scrape_board(
            &linkedin_url, "h3.base-search-card__title", "h4.base-search-card__subtitle",
            ".base-search-card__metadata", "a.base-card__full-link", None,
            keywords
        ).await {
            jobs.extend(j);
        }

        Ok(jobs)
    }
}
