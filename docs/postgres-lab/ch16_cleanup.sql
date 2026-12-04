DROP TABLE IF EXISTS rls_demo;
ALTER TABLE events DISABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS partner_own_venue ON events;
DROP FUNCTION IF EXISTS lookup_concat(text), lookup_param(text);
REVOKE ALL ON ALL TABLES IN SCHEMA public FROM stagedoor_app, stagedoor_readonly, venue_partner;
REVOKE USAGE ON SCHEMA public FROM stagedoor_app, stagedoor_readonly;
DROP ROLE IF EXISTS stagedoor_app, stagedoor_readonly, venue_partner, rls_owner;
