DROP TABLE IF EXISTS seat_sales;
CREATE TABLE seat_sales (
  event_id int  NOT NULL,
  seat     text NOT NULL,
  buyer    text NOT NULL,
  sold_at  timestamptz NOT NULL DEFAULT now()
);
