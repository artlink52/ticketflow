-- Add up migration script here
CREATE TABLE refresh_sessions
(
    id                  UUID PRIMARY KEY,
    user_id             UUID        NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    token_hash          BYTEA       NOT NULL UNIQUE,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT now(),
    expires_at          TIMESTAMPTZ NOT NULL,
    absolute_expires_at TIMESTAMPTZ NOT NULL,
    revoked_at          TIMESTAMPTZ,

    CONSTRAINT refresh_sessions_token_hash_length_check
        CHECK (octet_length(token_hash) = 32),

    CONSTRAINT refresh_sessions_expiration_check
        CHECK (
            created_at < expires_at
                AND expires_at <= absolute_expires_at
            ),

    CONSTRAINT refresh_sessions_revocation_check
        CHECK (
            revoked_at IS NULL
                OR revoked_at >= created_at
            )
);

CREATE INDEX idx_refresh_sessions_user_id ON refresh_sessions (user_id);
