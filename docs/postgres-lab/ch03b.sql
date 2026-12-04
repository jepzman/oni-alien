SET timezone = 'Europe/Lisbon';
-- Madrid's show, stored as a bare local time (timestamp WITHOUT time zone) in a Lisbon-timezone server
SELECT '2027-05-14 21:00'::timestamp AT TIME ZONE 'Europe/Lisbon' AS if_read_as_lisbon,
       '2027-05-14 21:00'::timestamp AT TIME ZONE 'Europe/Madrid' AS the_real_instant;
