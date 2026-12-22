-- Book 3, chapter 17 · closing a period. A closed month takes no more entries: its statements are final, and a
-- correction goes into an open month, dated there.

-- ANCHOR: periods
CREATE TABLE closed_periods (
    month         DATE        PRIMARY KEY CHECK (extract(day FROM month) = 1),  -- the first day of the month
    closed_by     TEXT        NOT NULL,
    closed_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    closing_entry BIGINT      REFERENCES journal_entries (id)                  -- at the year's end only
);

CREATE TRIGGER closed_periods_append_only BEFORE UPDATE OR DELETE ON closed_periods
    FOR EACH ROW EXECUTE FUNCTION refuse_ledger_change();

-- The database's own check, for any program: no entry dated in a closed month.
CREATE FUNCTION refuse_closed_period() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF EXISTS (SELECT 1 FROM closed_periods WHERE month = date_trunc('month', NEW.entry_date)::date) THEN
        RAISE EXCEPTION 'the period % is closed: date the entry in an open period',
            to_char(NEW.entry_date, 'YYYY-MM');
    END IF;
    RETURN NEW;
END $$;

CREATE TRIGGER journal_entries_open_period BEFORE INSERT ON journal_entries
    FOR EACH ROW EXECUTE FUNCTION refuse_closed_period();
-- ANCHOR_END: periods
