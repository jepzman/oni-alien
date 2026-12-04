DROP TABLE IF EXISTS capacity;
CREATE TABLE capacity (event_id int PRIMARY KEY, remaining int NOT NULL CHECK (remaining >= 0));
INSERT INTO capacity VALUES (1, 10);
