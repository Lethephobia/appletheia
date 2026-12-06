CREATE TABLE users (
    id UUID PRIMARY KEY,
    status TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL,
    username TEXT,
    display_name TEXT,
    bio TEXT,
    picture JSONB,
    identity_ids UUID[] NOT NULL DEFAULT '{}'
);

CREATE INDEX users_status_id_idx ON users (status, id);
CREATE INDEX users_created_at_id_idx ON users (created_at, id) WHERE status <> 'deleted';
CREATE INDEX users_username_idx ON users (username) WHERE status <> 'deleted';

CREATE TABLE user_identities (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL,
    provider TEXT NOT NULL,
    subject TEXT NOT NULL,
    email TEXT
);

CREATE INDEX user_identities_user_id_idx ON user_identities (user_id);
