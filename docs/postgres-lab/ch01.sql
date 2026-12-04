CREATE EXTENSION IF NOT EXISTS pageinspect;
DROP TABLE IF EXISTS seats_demo;
CREATE TABLE seats_demo (id int PRIMARY KEY, label text, status text);
INSERT INTO seats_demo VALUES (1, 'A1', 'free'), (2, 'A2', 'free');

SELECT pg_backend_pid() AS my_backend, pg_relation_filepath('seats_demo') AS file;
SELECT ctid, xmin, xmax, * FROM seats_demo ORDER BY id;

UPDATE seats_demo SET status = 'sold' WHERE id = 1;
SELECT ctid, xmin, xmax, * FROM seats_demo ORDER BY id;

-- every row version on page 0, including the dead one
SELECT lp, t_xmin, t_xmax, t_ctid FROM heap_page_items(get_raw_page('seats_demo', 0));
