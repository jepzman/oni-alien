\i lab/schema.sql
SELECT setseed(0.42);

INSERT INTO venues (name, city, country, capacity)
  SELECT 'Venue ' || n, (ARRAY['Lisboa','Porto','Madrid','Barcelona','Faro'])[1 + n % 5],
         CASE WHEN n % 5 IN (2,3) THEN 'ES' ELSE 'PT' END, 1000
  FROM generate_series(1, 50) AS n;

INSERT INTO seats (venue_id, section, row_label, number)
  SELECT v.id, 'floor', chr(65 + r), n
  FROM venues v, generate_series(0, 24) AS r, generate_series(1, 40) AS n;       -- 1,000 seats each

INSERT INTO events (venue_id, title, starts_at, on_sale_at, status)
  SELECT v.id, 'Show ' || v.id || '-' || e,
         '2025-01-10 21:00+00'::timestamptz + (e * 12 + v.id % 12) * interval '1 day',
         '2025-01-10 21:00+00'::timestamptz + (e * 12 + v.id % 12) * interval '1 day' - interval '60 days',
         'done'
  FROM venues v, generate_series(0, 23) AS e;                                    -- 1,200 events

INSERT INTO fans (email, name, created_at)
  SELECT 'fan' || n || '@example.org', 'Fan ' || n, now() - random() * interval '3 years'
  FROM generate_series(1, 200000) AS n;

CREATE TEMP TABLE pairs AS
  SELECT row_number() OVER () AS rn, e.id AS event_id, s.id AS seat_id, e.on_sale_at AS on_sale_at
  FROM events e JOIN seats s ON s.venue_id = e.venue_id
  WHERE random() < 0.85;

INSERT INTO orders (fan_id, event_id, status, total, created_at)
  SELECT 1 + floor(random() * 200000)::bigint, event_id, 'paid', 25, on_sale_at + random() * interval '50 days'
  FROM pairs ORDER BY rn;

INSERT INTO tickets (order_id, event_id, seat_id, price, status, created_at)
  SELECT p.rn, p.event_id, p.seat_id, 25, CASE WHEN random() < 0.03 THEN 'cancelled' ELSE 'valid' END, o.created_at
  FROM pairs p JOIN orders o ON o.id = p.rn;

ANALYZE;
SELECT 'tickets' AS "table", count(*) FROM tickets UNION ALL SELECT 'orders', count(*) FROM orders
UNION ALL SELECT 'fans', count(*) FROM fans UNION ALL SELECT 'events', count(*) FROM events UNION ALL SELECT 'seats', count(*) FROM seats;
SELECT relname, pg_size_pretty(pg_total_relation_size(oid)) AS size FROM pg_class WHERE relname IN ('tickets','orders','fans') ORDER BY relname;
