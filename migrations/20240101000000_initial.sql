-- Initial schema for JobAgent

CREATE EXTENSION IF NOT EXISTS "uuid-ossp";
CREATE EXTENSION IF NOT EXISTS "pg_trgm";

-- Jobs table
CREATE TABLE IF NOT EXISTS jobs (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    title VARCHAR(500) NOT NULL,
    company VARCHAR(500) NOT NULL,
    location VARCHAR(500),
    description TEXT NOT NULL,
    url TEXT,
    source VARCHAR(100) NOT NULL,
    salary_min BIGINT,
    salary_max BIGINT,
    currency VARCHAR(10),
    job_type VARCHAR(100),
    remote BOOLEAN NOT NULL DEFAULT false,
    skills TEXT[] NOT NULL DEFAULT '{}',
    posted_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Users table
CREATE TABLE IF NOT EXISTS users (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    full_name VARCHAR(255) NOT NULL,
    email VARCHAR(255) NOT NULL UNIQUE,
    skills TEXT[] NOT NULL DEFAULT '{}',
    experience_years INT,
    resume_text TEXT,
    preferred_location VARCHAR(500),
    preferred_remote BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Unique constraint to prevent duplicate jobs from same source
CREATE UNIQUE INDEX IF NOT EXISTS idx_jobs_unique ON jobs (title, company, source);

-- Indexes
CREATE INDEX IF NOT EXISTS idx_jobs_title ON jobs USING gin (title gin_trgm_ops);
CREATE INDEX IF NOT EXISTS idx_jobs_skills ON jobs USING gin (skills);
CREATE INDEX IF NOT EXISTS idx_jobs_remote ON jobs (remote);
CREATE INDEX IF NOT EXISTS idx_jobs_source ON jobs (source);
CREATE INDEX IF NOT EXISTS idx_jobs_posted_at ON jobs (posted_at DESC);
CREATE INDEX IF NOT EXISTS idx_jobs_salary ON jobs (salary_min, salary_max);
CREATE INDEX IF NOT EXISTS idx_jobs_company ON jobs USING gin (company gin_trgm_ops);
CREATE INDEX IF NOT EXISTS idx_users_skills ON users USING gin (skills);
CREATE INDEX IF NOT EXISTS idx_users_email ON users (email);
