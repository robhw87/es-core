CREATE TABLE IF NOT EXISTS esc.cqrs_organisation (
    org_id UUID PRIMARY KEY,
);

CREATE TABLE IF NOT EXISTS esc.cqrs_sites (
    org_id UUID PRIMARY KEY,
    site_id UUID, 
);
CREATE TABLE IF NOT EXISTS esc.cqrs_users (
    user_id UUID PRIMARY KEY,
);


