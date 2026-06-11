use crate::models::{
    CoverLetterRequest, CoverLetterResponse, ExtractSkillsRequest, ExtractSkillsResponse,
    ResumeFeedbackRequest, ResumeFeedbackResponse,
};
use reqwest::Client;
use serde::{Deserialize, Serialize};

#[derive(Serialize)]
struct OllamaChatRequest {
    model: String,
    messages: Vec<OllamaMessage>,
    stream: bool,
    options: OllamaOptions,
}

#[derive(Serialize)]
struct OllamaMessage {
    role: String,
    content: String,
}

#[derive(Serialize)]
struct OllamaOptions {
    temperature: f64,
    num_predict: u32,
}

#[derive(Deserialize)]
#[allow(dead_code)]
struct OllamaChatResponse {
    message: OllamaResponseMessage,
    done: bool,
}

#[derive(Deserialize)]
struct OllamaResponseMessage {
    content: String,
}

pub struct AiService {
    client: Client,
    ollama_url: String,
    model: String,
}

impl AiService {
    pub fn new(ollama_url: String, model: String) -> Self {
        Self {
            client: Client::new(),
            ollama_url,
            model,
        }
    }

    async fn chat(&self, prompt: String, temperature: f64) -> anyhow::Result<String> {
        let body = OllamaChatRequest {
            model: self.model.clone(),
            messages: vec![OllamaMessage {
                role: "user".to_string(),
                content: prompt,
            }],
            stream: false,
            options: OllamaOptions {
                temperature,
                num_predict: 2000,
            },
        };

        let resp = self
            .client
            .post(format!("{}/api/chat", self.ollama_url))
            .json(&body)
            .send()
            .await?;

        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            anyhow::bail!("Ollama API returned {}: {}", status, text);
        }

        let data: OllamaChatResponse = resp.json().await?;
        Ok(data.message.content)
    }

    pub async fn generate_cover_letter(
        &self,
        req: CoverLetterRequest,
        job_title: &str,
        company: &str,
        job_description: &str,
    ) -> anyhow::Result<CoverLetterResponse> {
        let tone = req.tone.as_deref().unwrap_or("professional");
        let prompt = format!(
            "Write a {} cover letter for the following job application.\n\n\
             Job Title: {}\nCompany: {}\n\nJob Description:\n{}\n\n\
             Applicant Resume:\n{}\n\n\
             Write a compelling cover letter that highlights the applicant's relevant skills and experience. \
             Keep it concise (max 400 words) and tailored to this specific role.",
            tone, job_title, company, job_description, req.resume_text
        );

        let cover_letter = self.chat(prompt, 0.7).await?;

        Ok(CoverLetterResponse {
            cover_letter,
            job_title: job_title.to_string(),
            company: company.to_string(),
        })
    }

    pub async fn analyze_resume(
        &self,
        req: ResumeFeedbackRequest,
        job_title: &str,
        company: &str,
        job_description: &str,
    ) -> anyhow::Result<ResumeFeedbackResponse> {
        let prompt = format!(
            "Analyze this resume for a job application and provide specific feedback.\n\n\
             Job Title: {}\nCompany: {}\n\nJob Description:\n{}\n\n\
             Resume:\n{}\n\n\
             Provide your analysis in the following JSON format (no markdown, just raw JSON):\n\
             {{\n  \"score\": 0-100,\n  \"corrections\": [\"correction1\", \"correction2\"],\n  \
             \"suggestions\": [\"suggestion1\", \"suggestion2\"]\n}}\n\n\
             - 'corrections': specific things wrong with the resume (spelling, missing info, formatting, etc.)\n\
             - 'suggestions': ways to better tailor the resume to THIS specific job\n\
             - 'score': how well the resume matches the job requirements (0-100)",
            job_title, company, job_description, req.resume_text
        );

        let content = self.chat(prompt, 0.3).await?;

        let cleaned = content
            .trim()
            .trim_start_matches("```json")
            .trim_start_matches("```")
            .trim_end_matches("```")
            .trim();

        let feedback: ResumeFeedbackResponse = serde_json::from_str(cleaned)
            .unwrap_or(ResumeFeedbackResponse {
                score: 50,
                corrections: vec!["Could not parse AI response. Please try again.".to_string()],
                suggestions: vec!["Ensure your resume includes relevant keywords from the job description.".to_string()],
            });

        Ok(feedback)
    }

    pub async fn extract_skills(
        &self,
        req: ExtractSkillsRequest,
    ) -> anyhow::Result<ExtractSkillsResponse> {
        let prompt = format!(
            "Extract technical skills, programming languages, frameworks, tools, and technologies \
             from this resume. Also suggest the top 5 search keywords to find matching jobs.\n\n\
             Resume:\n{}\n\n\
             Respond in JSON format (no markdown, just raw JSON):\n\
             {{\n  \"skills\": [\"skill1\", \"skill2\", ...],\n  \
             \"suggested_keywords\": [\"keyword1\", \"keyword2\", ...]\n}}\n\n\
             Include ALL relevant skills found. suggested_keywords should be 3-5 short phrases \
             optimized for job search (e.g. \"rust developer\", \"react frontend\", \"devops engineer\").",
            req.resume_text
        );

        let content = self.chat(prompt, 0.2).await?;

        let cleaned = content
            .trim()
            .trim_start_matches("```json")
            .trim_start_matches("```")
            .trim_end_matches("```")
            .trim();

        let extracted: ExtractSkillsResponse = serde_json::from_str(cleaned)
            .unwrap_or_else(|_| {
                // Fallback: use keyword matching
                let skills = crate::scraper::extract_skills("resume", &req.resume_text);
                let keywords = if skills.is_empty() {
                    vec!["software engineer".to_string()]
                } else {
                    skills.iter().take(3).cloned().collect()
                };
                ExtractSkillsResponse {
                    skills,
                    suggested_keywords: keywords,
                }
            });

        Ok(extracted)
    }
}
