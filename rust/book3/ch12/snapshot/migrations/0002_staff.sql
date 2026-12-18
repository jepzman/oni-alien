-- Book 3, chapter 5 · who may use the back office: staff with passwords, and tills with tokens.
CREATE TABLE staff (
    id            BIGINT      GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    username      TEXT        NOT NULL UNIQUE CHECK (username ~ '^[a-z][a-z0-9._-]{2,31}$'),
    password_hash TEXT        NOT NULL,  -- an Argon2id PHC string, never the password
    role          TEXT        NOT NULL CHECK (role IN ('cashier', 'manager', 'owner')),
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- A signed-in browser. The cookie holds a random token; only its SHA-256 is stored, so a copy of this table
-- can't be used to sign in.
CREATE TABLE sessions (
    token_hash TEXT        PRIMARY KEY,
    staff_id   BIGINT      NOT NULL REFERENCES staff (id) ON DELETE CASCADE,
    expires_at TIMESTAMPTZ NOT NULL
);

-- A till's long-lived token, sent as "Authorization: Bearer …". Revoked, never deleted.
CREATE TABLE till_tokens (
    token_hash TEXT        PRIMARY KEY,
    till_name  TEXT        NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    revoked_at TIMESTAMPTZ
);
