# Building the backends for the labs (Handbook 8)

Prebuilt downloads (GitHub releases, dl.grafana.com) and Docker are not available in the authoring environment, but the Go module proxy is.
Everything below was built from source on a 4-core container with Go 1.26 (the toolchain switches itself). Binaries are not committed (50–230 MB each).

| Tool | How it was built | Notes |
| --- | --- | --- |
| OpenTelemetry Collector | `go install go.opentelemetry.io/collector/cmd/builder@latest`, then `builder --config docs/obs-lab/otelcol/builder.yaml` | v0.166.0, about two minutes, 53 MB. Pin the version: option names change (the Prometheus exporter's `resource_to_telemetry_conversion` is gated off; use `resource_constant_labels: {included: [...]}`) |
| Prometheus, promtool | `GOBIN=… go install github.com/prometheus/prometheus/cmd/prometheus@latest` (and `…/cmd/promtool@latest`) | v0.316.0 of the module (Prometheus 3.x); no web UI, which the labs do not need |
| node_exporter | `go install github.com/prometheus/node_exporter@latest` | |
| Alertmanager, amtool | copy the module from `$(go env GOMODCACHE)` to a writable directory, `mkdir -p ui/app/dist && echo '<html></html>' > ui/app/dist/index.html`, then `go build ./cmd/alertmanager ./cmd/amtool` | the module zip lacks the built UI assets that `go:embed` needs |
| Loki | `go mod download github.com/grafana/loki/v3@latest`, copy the module directory to a writable place, `go mod edit -dropreplace github.com/grafana/loki/pkg/push`, `go mod download github.com/grafana/loki/pkg/push@<the version in go.mod>`, then `GOFLAGS=-mod=mod go build ./cmd/loki` | v3.7.11, 232 MB; the nested `pkg/push` module is missing from the module zip |
| Tempo | copy of `github.com/grafana/tempo@main` from the module cache, `GOFLAGS=-mod=mod go build ./cmd/tempo` | builds and starts, but Tempo 3 ingests through a Kafka-compatible queue that is not available here: no trace could be stored, so chapter 12's trace search is a Python model |
| Grafana | not built | needs a Node.js front-end build; chapter 11 generates dashboard JSON and runs its queries against Prometheus instead |

Defaults that had to be changed for the labs, and why they matter in the chapters: Loki `ingestion_rate_mb` (4 MB/s default) and the old/future-sample limits; Prometheus cannot ingest live samples after a backfilled block dated in the future (chapter 10 runs two instances).
