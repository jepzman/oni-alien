-- Book 4, chapter 7 · the tills in the field: each till's last heartbeat, every Z reading's e-journal hash as first
-- reported, any later report that disagrees, and crash reports the shop agreed to send.
-- ANCHOR: field
CREATE TABLE till_status (
    till             TEXT        PRIMARY KEY,
    version          TEXT        NOT NULL,
    till_clock       TEXT        NOT NULL,   -- as the till sent it, Philippine time
    skew_seconds     INTEGER     NOT NULL,   -- its clock minus ours, when it was heard from
    waiting          INTEGER     NOT NULL,
    held             INTEGER     NOT NULL,
    catalogue_cursor BIGINT      NOT NULL,
    last_seen_at     TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- The first hash a till reported for each Z reading. Never updated: a different report goes to journal_mismatches.
CREATE TABLE journal_heads (
    till          TEXT        NOT NULL,
    z_counter     BIGINT      NOT NULL,
    taken_at      TEXT        NOT NULL,
    hash          TEXT        NOT NULL,
    first_seen_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (till, z_counter)
);

CREATE TABLE journal_mismatches (
    till          TEXT        NOT NULL,
    z_counter     BIGINT      NOT NULL,
    reported_hash TEXT        NOT NULL,
    reported_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (till, z_counter, reported_hash)
);

CREATE TABLE crash_reports (
    id          BIGINT      GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    till        TEXT        NOT NULL,
    version     TEXT        NOT NULL,
    report      TEXT        NOT NULL,
    received_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
-- ANCHOR_END: field

DO $$
BEGIN
    IF EXISTS (SELECT FROM pg_roles WHERE rolname = 'back_office_app') THEN
        GRANT UPDATE ON till_status TO back_office_app;  -- each heartbeat replaces the last
    END IF;
END $$;
