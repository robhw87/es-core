-- Add migration script here
CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

CREATE SCHEMA IF NOT EXISTS esc;

CREATE TABLE IF NOT EXISTS esc.main (
    id UUID PRIMARY KEY DEFAULT uuidv7(),
    org_id UUID NOT NULL,
    site_id UUID,                                  -- NULL = org-scoped stream
    record_id UUID NOT NULL,
    record_type TEXT NOT NULL,                     -- 'domain|subdomain'
    sequence_number BIGINT NOT NULL,               -- per-stream, > 0
    event_type TEXT NOT NULL,
    envelope_version INTEGER NOT NULL DEFAULT 1,
    occurred_at TIMESTAMPTZ NOT NULL,              -- event time (replay)
    payload JSONB NOT NULL,
    metadata JSONB NOT NULL DEFAULT '{}'::jsonb,   -- NOT NULL
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(), -- append time (audit)
    CONSTRAINT record_sequence_positive CHECK (sequence_number > 0),
    CONSTRAINT record_stream_unique
        UNIQUE NULLS NOT DISTINCT (org_id, site_id, record_type, record_id, sequence_number),
    CONSTRAINT record_type_format CHECK (record_type ~ '^[^|]+\|[^|]+$'),
    CONSTRAINT event_type_not_empty CHECK (event_type != ''),
    CONSTRAINT envelope_version_positive CHECK (envelope_version >= 1)
);

-- Replay / time-travel by event time
CREATE INDEX IF NOT EXISTS idx_org_occurred
    ON esc.main (org_id, occurred_at);

-- Audit by append time
CREATE INDEX IF NOT EXISTS idx_org_created
    ON esc.main (org_id, created_at);

-- Append-only role
CREATE OR REPLACE FUNCTION prevent_event_modification()
RETURNS TRIGGER AS $$
BEGIN
    IF TG_OP = 'UPDATE' THEN
        RAISE EXCEPTION 'records are append-only. Updates are not allowed.'
            USING ERRCODE = 'P0001';
    END IF;
    IF TG_OP = 'DELETE' THEN
        RAISE EXCEPTION 'records are append-only. Deletes are not allowed.'
            USING ERRCODE = 'P0002';
    END IF;
    RETURN NULL;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER records_append_only
    BEFORE UPDATE OR DELETE ON esc.main
    FOR EACH ROW
    EXECUTE FUNCTION prevent_event_modification();


