"""Chapter 13 lab: what telemetry volume does to a bill. A calculator, not a quote.
PRICES: the CloudWatch figures are list prices read from AWS's pricing pages on 2026-12-04 (US East, N. Virginia); they change and differ by Region.
VOLUMES: every Stagedoor volume below is an assumption made for this book, not a measurement. Change them and re-run."""
# --- prices (USD), read 2026-12-04 -------------------------------------------------------------------------------------------------
LOG_INGEST_PER_GB = 0.50                                   # CloudWatch Logs standard ingestion, per GB (first 5 GB a month free: ignored here)
CUSTOM_METRIC_TIERS = [(10_000, 0.30), (240_000, 0.10), (750_000, 0.05), (float("inf"), 0.02)]   # per metric per month, by monthly volume
OTEL_METRICS_PER_GB = 0.50                                 # CloudWatch OTel metrics ingestion, per GB (newer model: no per-metric charge)
# --- assumed Stagedoor volumes -------------------------------------------------------------------------------------------------------
services = 25
service_requests_per_day = 20_000_000                      # a front-end request touches about four services
bytes_per_log_line, lines_per_request = 250, 1
spans_per_service_request, bytes_per_span = 3, 400
def tiered(n):
    total, left = 0.0, n
    for size, price in CUSTOM_METRIC_TIERS:
        take = min(left, size); total += take * price; left -= take
        if left <= 0: break
    return total
GB = 1e9
print("== 1. Logs: one INFO line per service request")
logs_gb = service_requests_per_day * lines_per_request * bytes_per_log_line * 30 / GB
for label, factor in (("as planned", 1), ("half the lines (drop the second line per request)", .5), ("half the size (no repeated fields)", .5)):
    print(f"   {label:<52}{logs_gb * factor:8.0f} GB/month  ->  ${logs_gb * factor * LOG_INGEST_PER_GB:8,.0f}/month ingestion")
print("\n== 2. Metrics priced per metric (the classic CloudWatch custom-metric model): what the label choices of Chapters 2 and 4 cost")
cases = [("one metric, labels route x status x region", 12 * 5 * 8), ("... plus app_version (6 values)", 12 * 5 * 8 * 6),
         ("one histogram, as Chapter 4 plans it (per service)", 20 * 3 * 8 * 5 * 14), ("that histogram for all 25 services", 20 * 3 * 8 * 5 * 14 * services),
         ("the same with fan_id as a label (200,000 fans)", 12 * 5 * 8 * 6 * 200_000)]
for label, n in cases:
    print(f"   {label:<54}{n:>14,} series  ->  ${tiered(n):>16,.0f}/month")
print("\n== 3. Traces: volume before and after sampling")
spans_gb = service_requests_per_day * spans_per_service_request * bytes_per_span * 30 / GB
for label, keep in (("keep everything", 1.0), ("keep 10% (head sampling)", 0.10), ("keep 10% plus all slow and failed (about +3% of requests, assumed)", 0.13)):
    print(f"   {label:<66}{spans_gb * keep:8,.0f} GB/month")
print(f"\n   (assumes {service_requests_per_day:,} service requests/day, {spans_per_service_request} spans each, {bytes_per_span} bytes per span)")
