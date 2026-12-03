\pset pager off
-- 1. out of the box, every role can create objects in public? (PostgreSQL 15+: no)
CREATE ROLE stagedoor_app LOGIN PASSWORD 'lab-only-secret';
CREATE ROLE stagedoor_readonly LOGIN;
SELECT has_schema_privilege('stagedoor_app','public','CREATE') AS can_create_in_public,
       has_table_privilege('stagedoor_app','fans','SELECT')    AS can_read_fans_yet;

-- 2. how the password is stored
SELECT left(rolpassword, 14) AS stored_as, rolpassword = 'lab-only-secret' AS plaintext
FROM pg_authid WHERE rolname = 'stagedoor_app';

-- 3. grant only what each role needs
GRANT USAGE ON SCHEMA public TO stagedoor_app, stagedoor_readonly;
GRANT SELECT, INSERT, UPDATE ON orders, tickets TO stagedoor_app;
GRANT SELECT ON fans, events, venues, seats TO stagedoor_app;
GRANT SELECT ON ALL TABLES IN SCHEMA public TO stagedoor_readonly;
-- fans.email is personal data: the read-only role gets every column except email
REVOKE SELECT ON fans FROM stagedoor_readonly;
GRANT SELECT (id, name, created_at) ON fans TO stagedoor_readonly;

\echo == as stagedoor_app
SET ROLE stagedoor_app;
SELECT count(*) AS orders_visible FROM orders;
DELETE FROM orders WHERE id = 1;
DROP TABLE orders;
RESET ROLE;
\echo == as stagedoor_readonly
SET ROLE stagedoor_readonly;
SELECT id, name FROM fans LIMIT 1;
SELECT email FROM fans LIMIT 1;
UPDATE orders SET status = 'x' WHERE id = 1;
RESET ROLE;
