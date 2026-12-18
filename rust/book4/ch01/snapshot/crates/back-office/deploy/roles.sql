-- Book 3, chapter 21 · who may do what in the back office's database. Run once, as a database superuser:
--   psql -v database=back_office -v owner_password=… -v app_password=… -f roles.sql
-- Two roles. back_office_owner owns the tables and runs the migrations (`back-office migrate`, which also applies
-- migration 0009's grants). back_office_app is what the server connects as: it can read and add, and update the
-- few things that change, but it can't alter a table, switch off a trigger or delete from the books.

-- ANCHOR: roles
CREATE ROLE back_office_owner LOGIN PASSWORD :'owner_password';
CREATE ROLE back_office_app LOGIN PASSWORD :'app_password';
CREATE DATABASE :"database" OWNER back_office_owner;
\connect :database
REVOKE ALL ON SCHEMA public FROM PUBLIC;
GRANT USAGE ON SCHEMA public TO back_office_app;

-- Every table and sequence the owner creates, now or in a later migration: read and add.
SET ROLE back_office_owner;
ALTER DEFAULT PRIVILEGES IN SCHEMA public GRANT SELECT, INSERT ON TABLES TO back_office_app;
ALTER DEFAULT PRIVILEGES IN SCHEMA public GRANT USAGE ON SEQUENCES TO back_office_app;
RESET ROLE;
-- ANCHOR_END: roles
