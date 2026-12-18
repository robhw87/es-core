-- Add migration script here
CREATE TABLE IF NOT EXISTS escore.site_events (
    id UUID PRIMARY KEY DEFAULT uuidv7(),
    entity_id UUID NOT NULL,
    site_id UUID NOT NULL,                                  -- NULL = aggregate-scoped stream
    aggregate_id UUID NOT NULL,
    aggregate_type TEXT NOT NULL,                     
    sequence_number BIGINT NOT NULL,               
    event_type TEXT NOT NULL,
    envelope_version INTEGER NOT NULL DEFAULT 1,
    occurred_at TIMESTAMPTZ NOT NULL,             
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(), -- append time (audit)
    CONSTRAINT aggregate_sequence_positive CHECK (sequence_number > 0),
    CONSTRAINT aggregate_stream_unique
        UNIQUE NULLS NOT DISTINCT (entity_id, site_id, aggregate_id, aggregate_type, sequence_number),
    CONSTRAINT aggregate_type_not_empty CHECK (aggregate_type !=''),
    CONSTRAINT event_type_not_empty CHECK (event_type != ''),
    CONSTRAINT envelope_version_positive CHECK (envelope_version >= 1)

);

-- Replay / time-travel by event time
CREATE INDEX IF NOT EXISTS idx_aggregate_occurred
    ON escore.site_events (entity_id, site_id, aggregate_id, occurred_at);

-- Audit by append time
CREATE INDEX IF NOT EXISTS idx_aggregate_created
    ON escore.site_events (entity_id, site_id, aggregate_id, created_at);

CREATE TRIGGER records_append_only
    BEFORE UPDATE OR DELETE ON escore.site_events
    FOR EACH ROW
    EXECUTE FUNCTION prevent_event_modification();


