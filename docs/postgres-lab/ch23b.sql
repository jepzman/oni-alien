\pset pager off
-- From the load test: 579,720 purchases grew orders+tickets from 345 MB to 580 MB; steady WAL was about 1.2 kB per purchase.
WITH m AS (
  SELECT (580 - 345) * 1024.0 * 1024 / 579720.0 AS bytes_per_purchase,
         1200::numeric AS wal_bytes_per_purchase,
         3000000::numeric AS purchases_per_month,      -- an assumption: Stagedoor's busy-month volume
         12::numeric AS months,
         1200::numeric AS peak_purchases_per_second     -- the Maré plan (Handbook 4)
)
SELECT round(bytes_per_purchase)                                              AS bytes_per_purchase,
       pg_size_pretty((bytes_per_purchase * purchases_per_month * months)::bigint) AS growth_in_12_months,
       pg_size_pretty((wal_bytes_per_purchase * purchases_per_month / 30.0)::bigint) AS wal_per_average_day,
       pg_size_pretty((wal_bytes_per_purchase * peak_purchases_per_second)::bigint)  AS wal_per_second_at_peak,
       pg_size_pretty((wal_bytes_per_purchase * peak_purchases_per_second * 600)::bigint) AS wal_in_a_ten_minute_on_sale
FROM m;
