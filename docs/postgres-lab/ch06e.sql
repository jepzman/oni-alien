\timing on
-- 100,000 more rows into the copy, first with no indexes...
INSERT INTO tickets_copy SELECT * FROM tickets LIMIT 100000;
CREATE INDEX tc1 ON tickets_copy (order_id);
CREATE INDEX tc2 ON tickets_copy (event_id);
CREATE INDEX tc3 ON tickets_copy (seat_id);
CREATE INDEX tc4 ON tickets_copy (created_at);
CREATE INDEX tc5 ON tickets_copy (status, event_id);
-- ...and again with five
INSERT INTO tickets_copy SELECT * FROM tickets LIMIT 100000;
