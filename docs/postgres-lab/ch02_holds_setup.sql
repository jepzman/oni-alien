DROP TABLE IF EXISTS seat_holds;
CREATE TABLE seat_holds (
  seat    text PRIMARY KEY,
  held_by text
);
INSERT INTO seat_holds (seat) VALUES ('B1'), ('B2'), ('B3');
