-- Book 3, chapter 18 · certificates of creditable tax withheld at source (BIR Form 2307) received from business
-- buyers. The buyer paid the invoice less the tax it withheld, and handed over the certificate for the difference;
-- the shop claims it against its income tax. Recorded, not calculated: the buyer decides what to withhold.

-- ANCHOR: certificates
CREATE TABLE withholding_certificates (
    id                BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    till              TEXT   NOT NULL,
    invoice_no        BIGINT NOT NULL,
    received_on       DATE   NOT NULL,
    payor_tin         TEXT   NOT NULL CHECK (payor_tin ~ '^[0-9]{3}-[0-9]{3}-[0-9]{3}-[0-9]{5}$'),
    payor_name        TEXT   NOT NULL CHECK (length(trim(payor_name)) > 0),
    atc               TEXT   NOT NULL CHECK (atc ~ '^[A-Z]{2}[0-9]{3}$'),  -- the alphanumeric tax code on the form
    income_centavos   BIGINT NOT NULL CHECK (income_centavos > 0),          -- the amount the tax was worked out on
    withheld_centavos BIGINT NOT NULL CHECK (withheld_centavos > 0 AND withheld_centavos < income_centavos),
    entry_id          BIGINT NOT NULL UNIQUE REFERENCES journal_entries (id),
    UNIQUE (till, invoice_no),                                               -- one certificate per invoice
    FOREIGN KEY (till, invoice_no) REFERENCES till_sales (till, invoice_no)
);

CREATE TRIGGER withholding_certificates_append_only BEFORE UPDATE OR DELETE ON withholding_certificates
    FOR EACH ROW EXECUTE FUNCTION refuse_ledger_change();
-- ANCHOR_END: certificates
