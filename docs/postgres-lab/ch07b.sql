SET random_page_cost = 1.1;
EXPLAIN (ANALYZE, COSTS OFF, TIMING OFF, SUMMARY OFF)
SELECT e.id, e.title, count(t.id) AS tickets
FROM events e LEFT JOIN tickets t ON t.event_id = e.id
WHERE e.venue_id = 7
GROUP BY e.id, e.title ORDER BY e.id;
