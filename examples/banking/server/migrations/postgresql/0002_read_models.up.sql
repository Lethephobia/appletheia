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

CREATE TABLE organizations (
    id UUID PRIMARY KEY,
    status TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL,
    owner_user_id UUID NOT NULL,
    handle TEXT NOT NULL,
    display_name TEXT NOT NULL,
    description TEXT,
    website_url TEXT,
    picture JSONB
);

CREATE INDEX organizations_status_id_idx ON organizations (status, id);
CREATE INDEX organizations_created_at_id_idx ON organizations (created_at, id) WHERE status <> 'deleted';
CREATE INDEX organizations_handle_idx ON organizations (handle) WHERE status <> 'deleted';

CREATE TABLE organization_memberships (
    id UUID PRIMARY KEY,
    status TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL,
    organization_id UUID NOT NULL,
    user_id UUID NOT NULL
);

CREATE INDEX organization_memberships_organization_id_id_idx
    ON organization_memberships (organization_id, id) WHERE status <> 'deleted';
CREATE INDEX organization_memberships_organization_id_created_at_id_idx
    ON organization_memberships (organization_id, created_at, id) WHERE status <> 'deleted';
CREATE INDEX organization_memberships_user_id_id_idx
    ON organization_memberships (user_id, id) WHERE status <> 'deleted';
CREATE INDEX organization_memberships_user_id_created_at_id_idx
    ON organization_memberships (user_id, created_at, id) WHERE status <> 'deleted';

CREATE TABLE organization_invitations (
    id UUID PRIMARY KEY,
    status TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL,
    issued_at TIMESTAMPTZ NOT NULL,
    expires_at TIMESTAMPTZ NOT NULL,
    resolved_at TIMESTAMPTZ,
    organization_id UUID NOT NULL,
    invitee_id UUID NOT NULL,
    issuer_user_id UUID
);

CREATE INDEX organization_invitations_organization_id_id_idx
    ON organization_invitations (organization_id, id);
CREATE INDEX organization_invitations_organization_id_created_at_id_idx
    ON organization_invitations (organization_id, created_at, id);
CREATE INDEX organization_invitations_organization_id_issued_at_id_idx
    ON organization_invitations (organization_id, issued_at, id);
CREATE INDEX organization_invitations_organization_id_expires_at_id_idx
    ON organization_invitations (organization_id, expires_at, id);
CREATE INDEX organization_invitations_invitee_id_id_idx
    ON organization_invitations (invitee_id, id);
CREATE INDEX organization_invitations_invitee_id_created_at_id_idx
    ON organization_invitations (invitee_id, created_at, id);
CREATE INDEX organization_invitations_invitee_id_issued_at_id_idx
    ON organization_invitations (invitee_id, issued_at, id);
CREATE INDEX organization_invitations_invitee_id_expires_at_id_idx
    ON organization_invitations (invitee_id, expires_at, id);

CREATE TABLE organization_join_requests (
    id UUID PRIMARY KEY,
    status TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL,
    resolved_at TIMESTAMPTZ,
    organization_id UUID NOT NULL,
    requester_id UUID NOT NULL
);

CREATE INDEX organization_join_requests_organization_id_id_idx
    ON organization_join_requests (organization_id, id);
CREATE INDEX organization_join_requests_organization_id_created_at_id_idx
    ON organization_join_requests (organization_id, created_at, id);
CREATE INDEX organization_join_requests_requester_id_id_idx
    ON organization_join_requests (requester_id, id);
CREATE INDEX organization_join_requests_requester_id_created_at_id_idx
    ON organization_join_requests (requester_id, created_at, id);
