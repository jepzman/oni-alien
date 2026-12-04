-- Stagedoor's ticketing schema, version 2 (the one Sasha designs in chapter 4)
DROP TABLE IF EXISTS tickets, seat_holds, orders, seats, events, fans, venues CASCADE;

CREATE TABLE venues (
  id        int GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  name      text NOT NULL,
  city      text NOT NULL,
  country   char(2) NOT NULL CHECK (country ~ '^[A-Z]{2}$'),
  capacity  int  NOT NULL CHECK (capacity > 0)
);

CREATE TABLE seats (
  id        int GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  venue_id  int  NOT NULL REFERENCES venues(id),
  section   text NOT NULL,
  row_label text NOT NULL,
  number    int  NOT NULL CHECK (number > 0),
  UNIQUE (venue_id, section, row_label, number)
);

CREATE TABLE events (
  id         int GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  venue_id   int  NOT NULL REFERENCES venues(id),
  title      text NOT NULL,
  starts_at  timestamptz NOT NULL,
  on_sale_at timestamptz NOT NULL,
  status     text NOT NULL DEFAULT 'draft' CHECK (status IN ('draft','on_sale','sold_out','done','cancelled')),
  CHECK (on_sale_at < starts_at)
);

CREATE TABLE fans (
  id         bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  email      text NOT NULL,
  name       text NOT NULL,
  created_at timestamptz NOT NULL DEFAULT now()
);
CREATE UNIQUE INDEX fans_email_unique ON fans (lower(email));

CREATE TABLE orders (
  id         bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  fan_id     bigint NOT NULL REFERENCES fans(id),
  event_id   int    NOT NULL REFERENCES events(id),
  status     text   NOT NULL DEFAULT 'pending' CHECK (status IN ('pending','paid','refunded','failed')),
  total      numeric(10,2) NOT NULL CHECK (total >= 0),
  currency   char(3) NOT NULL DEFAULT 'EUR',
  created_at timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE tickets (
  id         bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  order_id   bigint NOT NULL REFERENCES orders(id),
  event_id   int    NOT NULL REFERENCES events(id),
  seat_id    int    NOT NULL REFERENCES seats(id),
  price      numeric(8,2) NOT NULL CHECK (price >= 0),
  status     text   NOT NULL DEFAULT 'valid' CHECK (status IN ('valid','cancelled','scanned')),
  created_at timestamptz NOT NULL DEFAULT now()
);
-- one live ticket per seat per event; cancelled tickets stay as history and free the seat
CREATE UNIQUE INDEX one_live_ticket_per_seat ON tickets (event_id, seat_id) WHERE status <> 'cancelled';

CREATE TABLE seat_holds (
  event_id   int    NOT NULL REFERENCES events(id),
  seat_id    int    NOT NULL REFERENCES seats(id),
  fan_id     bigint NOT NULL REFERENCES fans(id),
  expires_at timestamptz NOT NULL,
  PRIMARY KEY (event_id, seat_id)
);
