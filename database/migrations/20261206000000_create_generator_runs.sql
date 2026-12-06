CREATE TABLE generator_runs (
    id BIGSERIAL PRIMARY KEY,
    meeting_id TEXT NOT NULL,
    generator TEXT NOT NULL,
    model TEXT NOT NULL,
    transcript_sha256 TEXT NOT NULL,
    output JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (meeting_id, generator)
);
