-- Book 4, chapter 12: the oldest till version the back office accepts sales and refunds from. One row. A manager
-- raises it with `back-office min-till-version`, once every till runs that version or later.
CREATE TABLE till_policy (
    only_row boolean PRIMARY KEY DEFAULT true CHECK (only_row),
    min_version text NOT NULL DEFAULT '0.0.0',
    changed_at timestamptz NOT NULL DEFAULT now(),
    changed_by text NOT NULL DEFAULT 'installation'
);
INSERT INTO till_policy DEFAULT VALUES;
