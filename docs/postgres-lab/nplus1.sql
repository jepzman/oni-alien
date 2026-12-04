\set v random(1, 50)
\set base (:v - 1) * 24 + 1
SELECT id, title FROM events WHERE venue_id = :v ORDER BY id;
SELECT count(*) FROM tickets WHERE event_id = :base + 0;
SELECT count(*) FROM tickets WHERE event_id = :base + 1;
SELECT count(*) FROM tickets WHERE event_id = :base + 2;
SELECT count(*) FROM tickets WHERE event_id = :base + 3;
SELECT count(*) FROM tickets WHERE event_id = :base + 4;
SELECT count(*) FROM tickets WHERE event_id = :base + 5;
SELECT count(*) FROM tickets WHERE event_id = :base + 6;
SELECT count(*) FROM tickets WHERE event_id = :base + 7;
SELECT count(*) FROM tickets WHERE event_id = :base + 8;
SELECT count(*) FROM tickets WHERE event_id = :base + 9;
SELECT count(*) FROM tickets WHERE event_id = :base + 10;
SELECT count(*) FROM tickets WHERE event_id = :base + 11;
SELECT count(*) FROM tickets WHERE event_id = :base + 12;
SELECT count(*) FROM tickets WHERE event_id = :base + 13;
SELECT count(*) FROM tickets WHERE event_id = :base + 14;
SELECT count(*) FROM tickets WHERE event_id = :base + 15;
SELECT count(*) FROM tickets WHERE event_id = :base + 16;
SELECT count(*) FROM tickets WHERE event_id = :base + 17;
SELECT count(*) FROM tickets WHERE event_id = :base + 18;
SELECT count(*) FROM tickets WHERE event_id = :base + 19;
SELECT count(*) FROM tickets WHERE event_id = :base + 20;
SELECT count(*) FROM tickets WHERE event_id = :base + 21;
SELECT count(*) FROM tickets WHERE event_id = :base + 22;
SELECT count(*) FROM tickets WHERE event_id = :base + 23;
