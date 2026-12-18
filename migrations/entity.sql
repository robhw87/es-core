-- Add migration script here
CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

CREATE SCHEMA IF NOT EXISTS escore;

CREATE TABLE IF NOT EXISTS escore.entity_events (
    id UUID PRIMARY KEY DEFAULT uuidv7(),
    entity_id UUID NOT NULL,
    aggregate_id UUID NOT NULL,
    aggregate_type TEXT NOT NULL,                     
    sequence_number BIGINT NOT NULL,               
    event_type TEXT NOT NULL,
    envelope_version INTEGER NOT NULL DEFAULT 1,
    occurred_at TIMESTAMPTZ NOT NULL,             
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(), -- append time (audit)
    CONSTRAINT record_sequence_positive CHECK (sequence_number > 0),
    CONSTRAINT record_stream_unique
        UNIQUE NULLS NOT DISTINCT (entity_id, aggregate_id, aggregate_type, sequence_number),
    CONSTRAINT aggregate_type_not_empty CHECK (aggregate_type !=''),
    CONSTRAINT event_type_not_empty CHECK (event_type != ''),
    CONSTRAINT envelope_version_positive CHECK (envelope_version >= 1)
);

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

    -- Replay / time-travel by event time
CREATE INDEX IF NOT EXISTS idx_aggregate_occurred
    ON escore.entity_events (entity_id, aggregate_id, occurred_at);

-- Audit by append time
CREATE INDEX IF NOT EXISTS idx_aggregate_created
    ON escore.entity_events (entity_id, aggregate_id, created_at);

CREATE TRIGGER records_append_only
    BEFORE UPDATE OR DELETE ON escore.entity_events
    FOR EACH ROW
    EXECUTE FUNCTION prevent_event_modification();




