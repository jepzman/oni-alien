//! Telling what the back office is doing (chapter 7): structured logs with a span per request, and metrics in
//! Prometheus's format. Logs answer "what happened to this request?"; metrics answer "how is it going overall?".
use std::time::Instant;

use axum::extract::{MatchedPath, Request};
use axum::middleware::Next;
use axum::response::Response;
use metrics_exporter_prometheus::{PrometheusBuilder, PrometheusHandle};
use tracing_subscriber::EnvFilter;

// ANCHOR: init
/// Logs to standard output: readable text by default, one JSON object per line with LOG_FORMAT=json (what log
/// collectors read). RUST_LOG picks what's logged, e.g. `info` or `back_office=debug,tower_http=info`.
pub fn init_logging() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    let logs = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false);
    if std::env::var("LOG_FORMAT").as_deref() == Ok("json") {
        logs.json().flatten_event(true).init();
    } else {
        logs.init();
    }
}

/// Installs the process-wide metrics recorder and returns the handle that renders `/metrics`.
pub fn init_metrics() -> PrometheusHandle {
    PrometheusBuilder::new()
        .install_recorder()
        .expect("a metrics recorder, installed once")
}
// ANCHOR_END: init

// ANCHOR: middleware
/// Counts every request and times it, labelled by method, route *pattern* and status. The pattern
/// (`/v1/products/{barcode}`), not the path: with one label value per barcode, the number of time series would
/// grow with the catalogue.
pub async fn record(request: Request, next: Next) -> Response {
    let started = Instant::now();
    let method = request.method().to_string();
    let route = request
        .extensions()
        .get::<MatchedPath>()
        .map_or("unmatched".to_string(), |p| p.as_str().to_string());
    let response = next.run(request).await;
    let status = response.status().as_u16().to_string();
    let labels = [("method", method), ("route", route), ("status", status)];
    metrics::counter!("http_requests_total", &labels).increment(1);
    metrics::histogram!("http_request_duration_seconds", &labels)
        .record(started.elapsed().as_secs_f64());
    response
}
// ANCHOR_END: middleware
