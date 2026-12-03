CREATE EXTENSION IF NOT EXISTS btree_gist;
DROP TABLE IF EXISTS price_tiers, venues_demo CASCADE;
CREATE TABLE venues_demo (
  id        int GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  name      text NOT NULL CHECK (length(btrim(name)) > 0),
  capacity  int  NOT NULL CHECK (capacity > 0),
  country   char(2) NOT NULL CHECK (country ~ '^[A-Z]{2}$')
);
CREATE TABLE price_tiers (
  venue_id   int  NOT NULL REFERENCES venues_demo(id),
  tier       text NOT NULL,
  price      numeric(8,2) NOT NULL CHECK (price >= 0),
  valid      tstzrange NOT NULL,
  EXCLUDE USING gist (venue_id WITH =, tier WITH =, valid WITH &&)   -- no overlapping prices
);
INSERT INTO venues_demo (name, capacity, country) VALUES ('Sala Ribeira', 900, 'PT');
INSERT INTO price_tiers VALUES (1, 'standing', 25.00, '[2027-01-01, 2027-03-01)');

\echo --- each of these must fail
INSERT INTO venues_demo (name, capacity, country) VALUES ('  ', 100, 'PT');
INSERT INTO venues_demo (name, capacity, country) VALUES ('Teatro', -5, 'PT');
INSERT INTO venues_demo (name, capacity, country) VALUES ('Teatro', 300, 'Portugal');
INSERT INTO price_tiers VALUES (99, 'standing', 25.00, '[2027-01-01, 2027-03-01)');
INSERT INTO price_tiers VALUES (1, 'standing', 30.00, '[2027-02-15, 2027-04-01)');

\echo --- this one is fine: touches but does not overlap
INSERT INTO price_tiers VALUES (1, 'standing', 30.00, '[2027-03-01, 2027-04-01)');

\echo --- the money and time traps
SELECT 0.1::float8 + 0.2::float8 = 0.3::float8 AS float_equal, 0.1::numeric + 0.2::numeric = 0.3::numeric AS numeric_equal;
SET timezone = 'Europe/Lisbon';
SELECT '2027-03-28 00:30 Europe/Lisbon'::timestamptz AS before_clocks, '2027-03-28 00:30 Europe/Lisbon'::timestamptz + interval '1 day' AS plus_one_day, '2027-03-28 00:30 Europe/Lisbon'::timestamptz + interval '24 hours' AS plus_24h;
