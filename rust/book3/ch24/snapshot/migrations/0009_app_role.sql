-- Book 3, chapter 21 · the server's own database role, back_office_app (deploy/roles.sql creates it), may add rows
-- to every table (roles.sql's default privileges) and change only these. Kept with the migrations so a new table
-- or a new kind of change is granted in the same commit that needs it. Where the role doesn't exist, as on a
-- developer's machine, this does nothing.
-- ANCHOR: grants
DO $$
BEGIN
    IF EXISTS (SELECT FROM pg_roles WHERE rolname = 'back_office_app') THEN
        GRANT UPDATE ON products, stock TO back_office_app;   -- a new price; stock levels (and FOR UPDATE locks)
        GRANT DELETE ON sessions TO back_office_app;          -- signing out
        GRANT UPDATE ON closed_periods TO back_office_app;    -- LOCK TABLE … IN EXCLUSIVE MODE needs it; the
                                                              -- append-only trigger still refuses any update
    END IF;
END $$;
-- ANCHOR_END: grants
