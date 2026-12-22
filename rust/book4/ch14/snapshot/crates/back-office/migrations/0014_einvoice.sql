-- Book 4, chapter 8 · electronic invoicing: every sale's e-invoice, written in the sale's posting transaction and
-- sent from here (the back office, which holds every till's sales and one signing key) when it's configured to.
-- Until then the rows wait, ready for when e-invoicing applies to the shop.
-- ANCHOR: outbox
CREATE TABLE einvoice_outbox (
    id           BIGINT      GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    till         TEXT        NOT NULL,
    invoice_no   BIGINT      NOT NULL,
    body         TEXT        NOT NULL,          -- the e-invoice's JSON, signed when it's sent
    attempts     INTEGER     NOT NULL DEFAULT 0,
    due_at       BIGINT      NOT NULL DEFAULT 0, -- Unix seconds
    last_error   TEXT,
    delivered_at TIMESTAMPTZ,
    held_at      TIMESTAMPTZ,
    answer       TEXT,                           -- the receiving system's acknowledgement, or its refusal
    created_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (till, invoice_no)
);
-- ANCHOR_END: outbox

DO $$
BEGIN
    IF EXISTS (SELECT FROM pg_roles WHERE rolname = 'back_office_app') THEN
        GRANT UPDATE ON einvoice_outbox TO back_office_app;  -- attempts, delivery, holds
    END IF;
END $$;
