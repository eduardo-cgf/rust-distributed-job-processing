CREATE TABLE jobs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    task_type VARCHAR(100) NOT NULL,
    payload JSONB NOT NULL,
    status VARCHAR(20) NOT NULL DEFAULT 'queued',
    created_at BIGINT NOT NULL
        DEFAULT floor(extract(epoch FROM now()))::BIGINT
);

CREATE INDEX idx_jobs_status_created_at
    ON jobs (status, created_at);