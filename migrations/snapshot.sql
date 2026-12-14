
CREATE TABLE IF NOT EXISTS esc.snap_organisation (
    org_id UUID NOT NULL
);

CREATE TABLE IF NOT EXISTS esc.snap_sites (
    org_id UUID PRIMARY KEY,
    site_id UUID, 
);
CREATE TABLE IF NOT EXISTS esc.snap_users (
    user_id UUID PRIMARY KEY,
);

