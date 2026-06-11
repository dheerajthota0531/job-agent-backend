pub fn extract_skills(title: &str, description: &str) -> Vec<String> {
    let common_skills = [
        "rust", "python", "javascript", "typescript", "go", "java",
        "c++", "c#", "ruby", "php", "swift", "kotlin",
        "react", "next.js", "node.js", "vue", "angular", "svelte",
        "aws", "gcp", "azure", "docker", "kubernetes", "linux",
        "sql", "postgresql", "mysql", "mongodb", "redis", "elasticsearch",
        "machine learning", "ai", "data science", "deep learning", "nlp",
        "devops", "sre", "backend", "frontend", "fullstack",
        "git", "ci/cd", "terraform", "ansible", "jenkins",
        "blockchain", "web3", "solana", "ethereum", "smart contracts",
        "graphql", "rest api", "grpc", "kafka", "rabbitmq",
        "typescript", "tailwind", "shadcn", "prisma", "drizzle",
        "python", "django", "flask", "fastapi",
        "rust", "actix", "axum", "tokio",
        "testing", "jest", "pytest", "cypress", "playwright",
        "mobile", "react native", "flutter", "ios", "android",
        "security", "cybersecurity", "penetration testing",
    ];

    let text = format!("{} {}", title, description).to_lowercase();
    let mut found: Vec<String> = common_skills
        .iter()
        .filter(|skill| text.contains(*skill))
        .map(|s| s.to_string())
        .collect();
    found.sort();
    found.dedup();
    found
}
