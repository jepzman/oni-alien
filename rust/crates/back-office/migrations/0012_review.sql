-- Book 4, chapter 6 · what a till sent and the back office refused: kept, so a person in the back office sees it,
-- not only the till that holds it. Resolved with a note; never deleted.
-- ANCHOR: refused
CREATE TABLE refused_documents (
    id          BIGINT      GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    till        TEXT        NOT NULL,
    kind        TEXT        NOT NULL CHECK (kind IN ('sale', 'refund')),
    number      BIGINT      NOT NULL,
    body        TEXT        NOT NULL,      -- the document as received
    status      INTEGER     NOT NULL,      -- 409, 422 …
    problem     TEXT        NOT NULL,      -- the answer's detail
    received_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    resolved_at TIMESTAMPTZ,
    resolved_by TEXT,
    note        TEXT
);
-- ANCHOR_END: refused

DO $$
BEGIN
    IF EXISTS (SELECT FROM pg_roles WHERE rolname = 'back_office_app') THEN
        GRANT UPDATE ON refused_documents TO back_office_app;  -- resolving
    END IF;
END $$;
