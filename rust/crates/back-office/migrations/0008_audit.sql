-- Book 3, chapter 19 · the audit trail: who changed what, recorded by the database itself for every change to the
-- tables that matter, whichever program made it, and chained by SHA-256 so that an edit to the trail shows.

-- ANCHOR: table
CREATE TABLE audit_log (
    id        BIGINT      GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    at        TIMESTAMPTZ NOT NULL DEFAULT clock_timestamp(),
    actor     TEXT        NOT NULL,   -- the application's user, or the database user when it didn't say
    action    TEXT        NOT NULL,   -- INSERT, UPDATE or DELETE
    subject   TEXT        NOT NULL,   -- the table
    key       TEXT        NOT NULL,   -- which row: a barcode, a username, an entry number
    old_row   TEXT,                   -- the row before, as JSON, without secrets
    new_row   TEXT,                   -- the row after
    prev_hash TEXT        NOT NULL,
    hash      TEXT        NOT NULL    -- SHA-256 of prev_hash and this row's fields
);

CREATE FUNCTION refuse_audit_change() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    RAISE EXCEPTION 'the audit trail is append-only: % refused', TG_OP;
END $$;

CREATE TRIGGER audit_log_append_only BEFORE UPDATE OR DELETE ON audit_log
    FOR EACH ROW EXECUTE FUNCTION refuse_audit_change();
CREATE TRIGGER audit_log_no_truncate BEFORE TRUNCATE ON audit_log
    FOR EACH STATEMENT EXECUTE FUNCTION refuse_audit_change();
-- ANCHOR_END: table

-- ANCHOR: trigger
-- One function for every audited table; its argument names the column that identifies a row. The actor is a
-- transaction-local setting the application sets (`SELECT set_config('app.actor', 'ana', true)`); a change made
-- without it, from psql say, is still recorded, under the database user's name.
CREATE FUNCTION audit_change() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE
    old_text TEXT;
    new_text TEXT;
    row_key  TEXT;
    who      TEXT;
    prev     TEXT;
BEGIN
    PERFORM pg_advisory_xact_lock(19019);  -- one writer at a time, so the chain has one order
    IF TG_OP <> 'INSERT' THEN old_text := (to_jsonb(OLD) - 'password_hash' - 'token_hash')::text; END IF;
    IF TG_OP <> 'DELETE' THEN new_text := (to_jsonb(NEW) - 'password_hash' - 'token_hash')::text; END IF;
    row_key := coalesce((CASE WHEN TG_OP <> 'DELETE' THEN to_jsonb(NEW) END) ->> TG_ARGV[0],
                        (CASE WHEN TG_OP <> 'INSERT' THEN to_jsonb(OLD) END) ->> TG_ARGV[0]);
    who := coalesce(nullif(current_setting('app.actor', true), ''), 'database user ' || session_user);
    SELECT hash INTO prev FROM audit_log ORDER BY id DESC LIMIT 1;
    prev := coalesce(prev, repeat('0', 64));
    INSERT INTO audit_log (actor, action, subject, key, old_row, new_row, prev_hash, hash)
    VALUES (who, TG_OP, TG_TABLE_NAME, row_key, old_text, new_text, prev,
            encode(sha256(convert_to(concat_ws(chr(31), prev, who, TG_OP, TG_TABLE_NAME, row_key,
                                               coalesce(old_text, ''), coalesce(new_text, '')), 'UTF8')), 'hex'));
    RETURN NULL;
END $$;

CREATE TRIGGER audit_products AFTER INSERT OR UPDATE OR DELETE ON products
    FOR EACH ROW EXECUTE FUNCTION audit_change('barcode');
CREATE TRIGGER audit_staff AFTER INSERT OR UPDATE OR DELETE ON staff
    FOR EACH ROW EXECUTE FUNCTION audit_change('username');
CREATE TRIGGER audit_till_tokens AFTER INSERT OR UPDATE OR DELETE ON till_tokens
    FOR EACH ROW EXECUTE FUNCTION audit_change('till_name');
CREATE TRIGGER audit_journal_entries AFTER INSERT ON journal_entries
    FOR EACH ROW EXECUTE FUNCTION audit_change('id');
CREATE TRIGGER audit_closed_periods AFTER INSERT ON closed_periods
    FOR EACH ROW EXECUTE FUNCTION audit_change('month');
CREATE TRIGGER audit_cash_counts AFTER INSERT ON cash_counts
    FOR EACH ROW EXECUTE FUNCTION audit_change('till');
CREATE TRIGGER audit_stock_counts AFTER INSERT ON stock_movements
    FOR EACH ROW WHEN (NEW.kind = 'count') EXECUTE FUNCTION audit_change('barcode');
CREATE TRIGGER audit_certificates AFTER INSERT ON withholding_certificates
    FOR EACH ROW EXECUTE FUNCTION audit_change('invoice_no');
-- ANCHOR_END: trigger
