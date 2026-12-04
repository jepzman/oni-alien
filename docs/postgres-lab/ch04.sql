\i lab/schema.sql

INSERT INTO venues (name, city, country, capacity) VALUES ('Sala Ribeira', 'Porto', 'PT', 6);
INSERT INTO seats (venue_id, section, row_label, number)
  SELECT 1, 'floor', 'A', n FROM generate_series(1, 6) AS n;
INSERT INTO events (venue_id, title, starts_at, on_sale_at, status)
  VALUES (1, 'Os Lumes', '2027-05-14 21:00+01', '2027-02-05 10:00+00', 'on_sale');
INSERT INTO fans (email, name) VALUES ('ana@example.org', 'Ana'), ('bruno@example.org', 'Bruno');
INSERT INTO orders (fan_id, event_id, status, total) VALUES (1, 1, 'paid', 25.00), (2, 1, 'paid', 25.00);

\echo --- Ana buys seat 1
INSERT INTO tickets (order_id, event_id, seat_id, price) VALUES (1, 1, 1, 25.00);
\echo --- Bruno tries the same seat
INSERT INTO tickets (order_id, event_id, seat_id, price) VALUES (2, 1, 1, 25.00);
\echo --- Ana cancels; Bruno can now buy it, and the history stays
UPDATE tickets SET status = 'cancelled' WHERE id = 1;
INSERT INTO tickets (order_id, event_id, seat_id, price) VALUES (2, 1, 1, 25.00);
SELECT id, order_id, seat_id, status FROM tickets ORDER BY id;

\echo --- a second Ana with different capitals
INSERT INTO fans (email, name) VALUES ('ANA@example.org', 'Ana again');
\echo --- an event that goes on sale after it starts
INSERT INTO events (venue_id, title, starts_at, on_sale_at) VALUES (1, 'Backwards', '2027-01-01 20:00+00', '2027-02-01 10:00+00');

\d tickets
