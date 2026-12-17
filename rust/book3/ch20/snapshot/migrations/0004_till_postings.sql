-- Book 3, chapter 15 · the tills' documents, as received, each with the journal entry it was posted as. Like the
-- ledger, append-only: a document is received once and never changed.

-- ANCHOR: sales
-- A sale, uploaded by the till that issued the invoice. (till, invoice number) is unique, which makes the upload
-- idempotent: a till that sends a sale twice (after a lost answer, say) gets the first one back.
CREATE TABLE till_sales (
    till                TEXT   NOT NULL,
    invoice_no          BIGINT NOT NULL CHECK (invoice_no >= 1),
    sold_on             DATE   NOT NULL,
    paid_with           TEXT   NOT NULL CHECK (paid_with IN ('cash', 'card', 'e-wallet')),
    amount_due_centavos BIGINT NOT NULL CHECK (amount_due_centavos >= 0),
    buyer_tin           TEXT,                     -- for business buyers: chapter 18's summary list of sales
    buyer_name          TEXT,
    document            TEXT   NOT NULL,          -- the sale as received, normalized JSON
    entry_id            BIGINT NOT NULL UNIQUE REFERENCES journal_entries (id),
    received_at         TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (till, invoice_no)
);
-- ANCHOR_END: sales

-- A refund: a credit memo with its own number, for some of the lines of one earlier sale (to verify, CPA question 12).
CREATE TABLE till_refunds (
    till             TEXT   NOT NULL,
    memo_no          BIGINT NOT NULL CHECK (memo_no >= 1),
    invoice_no       BIGINT NOT NULL,
    refunded_on      DATE   NOT NULL,
    paid_with        TEXT   NOT NULL CHECK (paid_with IN ('cash', 'card', 'e-wallet')),
    amount_centavos  BIGINT NOT NULL CHECK (amount_centavos >= 0),
    document         TEXT   NOT NULL,
    entry_id         BIGINT NOT NULL UNIQUE REFERENCES journal_entries (id),
    received_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (till, memo_no),
    FOREIGN KEY (till, invoice_no) REFERENCES till_sales (till, invoice_no)
);

-- The cash in a till's drawer, counted at the end of a day. A difference from what the sales say is posted to cash
-- short and over; an exact count posts nothing.
CREATE TABLE cash_counts (
    till              TEXT   NOT NULL,
    count_date        DATE   NOT NULL,
    float_centavos    BIGINT NOT NULL CHECK (float_centavos >= 0),
    expected_centavos BIGINT NOT NULL,
    counted_centavos  BIGINT NOT NULL CHECK (counted_centavos >= 0),
    counted_by        TEXT   NOT NULL,
    entry_id          BIGINT UNIQUE REFERENCES journal_entries (id),
    PRIMARY KEY (till, count_date)
);

-- A payout from the card acquirer: what the customers paid by card or e-wallet, less the fees.
CREATE TABLE card_settlements (
    reference       TEXT   PRIMARY KEY CHECK (length(trim(reference)) > 0),
    settled_on      DATE   NOT NULL,
    gross_centavos  BIGINT NOT NULL CHECK (gross_centavos > 0),
    fees_centavos   BIGINT NOT NULL CHECK (fees_centavos >= 0 AND fees_centavos < gross_centavos),
    entry_id        BIGINT NOT NULL UNIQUE REFERENCES journal_entries (id)
);

CREATE TRIGGER till_sales_append_only BEFORE UPDATE OR DELETE ON till_sales
    FOR EACH ROW EXECUTE FUNCTION refuse_ledger_change();
CREATE TRIGGER till_refunds_append_only BEFORE UPDATE OR DELETE ON till_refunds
    FOR EACH ROW EXECUTE FUNCTION refuse_ledger_change();
CREATE TRIGGER cash_counts_append_only BEFORE UPDATE OR DELETE ON cash_counts
    FOR EACH ROW EXECUTE FUNCTION refuse_ledger_change();
CREATE TRIGGER card_settlements_append_only BEFORE UPDATE OR DELETE ON card_settlements
    FOR EACH ROW EXECUTE FUNCTION refuse_ledger_change();
