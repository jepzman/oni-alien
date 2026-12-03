\set v random(1, 50)
SELECT e.id, e.title, count(t.id) AS tickets
FROM events e LEFT JOIN tickets t ON t.event_id = e.id
WHERE e.venue_id = :v
GROUP BY e.id, e.title ORDER BY e.id;
