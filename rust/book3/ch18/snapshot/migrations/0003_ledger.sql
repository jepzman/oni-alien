-- Book 3, chapter 14 · the general ledger: a chart of accounts, and journal entries that the database itself keeps
-- balanced and append-only, whatever program writes to it.

-- ANCHOR: accounts
-- The chart of accounts: a four-digit code whose first digit is the kind (1 assets, 2 liabilities, 3 equity,
-- 4 income, 5 cost of sales, 6 expenses). A contra account sits under a kind but normally has the other balance
-- (sales discounts reduce income, so they're debits). The account list is to confirm with the CPA (question 9).
CREATE TABLE accounts (
    code   TEXT    PRIMARY KEY CHECK (code ~ '^[1-6][0-9]{3}$'),
    name   TEXT    NOT NULL UNIQUE,
    kind   TEXT    NOT NULL CHECK (kind IN ('asset', 'liability', 'equity', 'income', 'expense')),
    contra BOOLEAN NOT NULL DEFAULT false,
    CHECK (left(code, 1) = CASE kind WHEN 'asset' THEN '1' WHEN 'liability' THEN '2' WHEN 'equity' THEN '3'
                                     WHEN 'income' THEN '4' ELSE left(code, 1) END),
    CHECK (kind <> 'expense' OR left(code, 1) IN ('5', '6'))
);

INSERT INTO accounts (code, name, kind, contra) VALUES
    ('1010', 'Cash on hand',                  'asset',     false),
    ('1020', 'Cash in bank',                  'asset',     false),
    ('1100', 'Card and e-wallet receivable',  'asset',     false),
    ('1200', 'Inventory',                     'asset',     false),
    ('1300', 'Input VAT',                     'asset',     false),
    ('1400', 'Creditable withholding tax',    'asset',     false),
    ('2010', 'Accounts payable',              'liability', false),
    ('2100', 'Output VAT payable',            'liability', false),
    ('2200', 'Percentage tax payable',        'liability', false),
    ('3010', 'Owner''s capital',              'equity',    false),
    ('3100', 'Retained earnings',             'equity',    false),
    ('4010', 'Sales, VATable',                'income',    false),
    ('4020', 'Sales, VAT-exempt',             'income',    false),
    ('4030', 'Sales, zero-rated',             'income',    false),
    ('4090', 'Sales discounts (SC/PWD)',      'income',    true),
    ('4100', 'Sales returns',                 'income',    true),
    ('5010', 'Cost of goods sold',            'expense',   false),
    ('6010', 'Cash short and over',           'expense',   false),
    ('6020', 'Card and e-wallet fees',        'expense',   false),
    ('6030', 'Percentage tax',                'expense',   false);
-- ANCHOR_END: accounts

-- ANCHOR: journal
-- A journal entry and its lines. Each line is a debit or a credit, never both, never zero.
CREATE TABLE journal_entries (
    id         BIGINT      GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    entry_date DATE        NOT NULL,
    memo       TEXT        NOT NULL CHECK (length(trim(memo)) > 0),
    source     TEXT        NOT NULL,            -- 'manual', 'reversal', and from chapter 15 the tills' documents
    reverses   BIGINT      UNIQUE REFERENCES journal_entries (id),  -- an entry can be reversed once
    posted_by  TEXT        NOT NULL,
    posted_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE journal_lines (
    entry_id        BIGINT NOT NULL REFERENCES journal_entries (id),
    line_no         INT    NOT NULL CHECK (line_no >= 1),
    account_code    TEXT   NOT NULL REFERENCES accounts (code),
    debit_centavos  BIGINT NOT NULL DEFAULT 0 CHECK (debit_centavos >= 0),
    credit_centavos BIGINT NOT NULL DEFAULT 0 CHECK (credit_centavos >= 0),
    PRIMARY KEY (entry_id, line_no),
    CHECK ((debit_centavos = 0) <> (credit_centavos = 0))
);
CREATE INDEX journal_lines_by_account ON journal_lines (account_code);
CREATE INDEX journal_entries_by_date ON journal_entries (entry_date);
-- ANCHOR_END: journal

-- ANCHOR: balanced
-- Every entry balances, checked when the transaction commits (DEFERRABLE INITIALLY DEFERRED), so that an entry and
-- its lines can be inserted one statement at a time. An entry without lines, or with one side only, fails too.
CREATE FUNCTION check_entry_balances() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE
    debits  BIGINT;
    credits BIGINT;
BEGIN
    SELECT coalesce(sum(debit_centavos), 0), coalesce(sum(credit_centavos), 0)
      INTO debits, credits
      FROM journal_lines WHERE entry_id = NEW.id;
    IF debits = 0 OR credits = 0 THEN
        RAISE EXCEPTION 'journal entry % needs at least one debit and one credit', NEW.id;
    END IF;
    IF debits <> credits THEN
        RAISE EXCEPTION 'journal entry % does not balance: debits % centavos, credits % centavos',
            NEW.id, debits, credits;
    END IF;
    RETURN NULL;
END $$;

CREATE CONSTRAINT TRIGGER entries_balance
    AFTER INSERT ON journal_entries DEFERRABLE INITIALLY DEFERRED
    FOR EACH ROW EXECUTE FUNCTION check_entry_balances();

-- Lines can't be added to an entry after the transaction that posted it.
CREATE FUNCTION check_line_in_new_entry() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF NOT EXISTS (SELECT 1 FROM journal_entries WHERE id = NEW.entry_id AND xmin = pg_current_xact_id()::xid) THEN
        RAISE EXCEPTION 'journal entry % is already posted: post a new entry instead', NEW.entry_id;
    END IF;
    RETURN NEW;
END $$;

CREATE TRIGGER lines_only_with_their_entry
    BEFORE INSERT ON journal_lines
    FOR EACH ROW EXECUTE FUNCTION check_line_in_new_entry();
-- ANCHOR_END: balanced

-- ANCHOR: append_only
-- Posted entries are never changed or deleted: a mistake is corrected by a reversing entry.
CREATE FUNCTION refuse_ledger_change() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    RAISE EXCEPTION 'the ledger is append-only: % on % refused; post a reversing entry instead', TG_OP, TG_TABLE_NAME;
END $$;

CREATE TRIGGER journal_entries_append_only BEFORE UPDATE OR DELETE ON journal_entries
    FOR EACH ROW EXECUTE FUNCTION refuse_ledger_change();
CREATE TRIGGER journal_lines_append_only BEFORE UPDATE OR DELETE ON journal_lines
    FOR EACH ROW EXECUTE FUNCTION refuse_ledger_change();
CREATE TRIGGER journal_entries_no_truncate BEFORE TRUNCATE ON journal_entries
    FOR EACH STATEMENT EXECUTE FUNCTION refuse_ledger_change();
CREATE TRIGGER journal_lines_no_truncate BEFORE TRUNCATE ON journal_lines
    FOR EACH STATEMENT EXECUTE FUNCTION refuse_ledger_change();
-- ANCHOR_END: append_only
