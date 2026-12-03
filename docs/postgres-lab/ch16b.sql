\pset pager off
-- A. SQL injection, done safely in a lab: the "application" builds a query from user input
CREATE OR REPLACE FUNCTION lookup_concat(p_email text) RETURNS bigint LANGUAGE plpgsql AS $$
DECLARE n bigint;
BEGIN
  EXECUTE 'SELECT count(*) FROM fans WHERE email = ''' || p_email || '''' INTO n;   -- WRONG: string concatenation
  RETURN n;
END $$;
CREATE OR REPLACE FUNCTION lookup_param(p_email text) RETURNS bigint LANGUAGE plpgsql AS $$
DECLARE n bigint;
BEGIN
  EXECUTE 'SELECT count(*) FROM fans WHERE email = $1' INTO n USING p_email;         -- RIGHT: parameter
  RETURN n;
END $$;
SELECT email AS a_real_email FROM fans WHERE id = 7 \gset
SELECT lookup_concat(:'a_real_email') AS concat_real, lookup_param(:'a_real_email') AS param_real;
SELECT lookup_concat($$' OR '1'='1$$) AS concat_attack, lookup_param($$' OR '1'='1$$) AS param_attack;

-- B. Row-level security: a venue partner sees only its own events
ALTER TABLE events ENABLE ROW LEVEL SECURITY;
CREATE ROLE venue_partner LOGIN;
GRANT SELECT ON events TO venue_partner;
CREATE POLICY partner_own_venue ON events FOR SELECT TO venue_partner
  USING (venue_id = current_setting('app.venue_id', true)::int);
SELECT count(*) AS events_total_as_owner FROM events;
SET ROLE venue_partner;
SELECT count(*) AS no_venue_set FROM events;
BEGIN; SET LOCAL app.venue_id = '3'; SELECT count(*) AS venue_3, min(venue_id), max(venue_id) FROM events; COMMIT;
RESET ROLE;
-- the table owner bypasses RLS too, unless it is forced (superusers always bypass)
CREATE ROLE rls_owner;
CREATE TABLE rls_demo (id int, venue_id int);
INSERT INTO rls_demo VALUES (1,1),(2,2);
ALTER TABLE rls_demo OWNER TO rls_owner;
ALTER TABLE rls_demo ENABLE ROW LEVEL SECURITY;
CREATE POLICY p ON rls_demo FOR SELECT TO venue_partner USING (venue_id = 1);
SET ROLE rls_owner;
SELECT count(*) AS owner_sees FROM rls_demo;
RESET ROLE;
ALTER TABLE rls_demo FORCE ROW LEVEL SECURITY;
SET ROLE rls_owner;
SELECT count(*) AS owner_sees_when_forced FROM rls_demo;
RESET ROLE;
SELECT count(*) AS superuser_sees_when_forced FROM rls_demo;
