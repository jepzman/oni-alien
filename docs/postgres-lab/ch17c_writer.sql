INSERT INTO scans(ticket_id, scanned_at, gate) VALUES (1 + (random()*1000000)::bigint, now()::timestamp, 'gate-1');
