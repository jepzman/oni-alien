# Only for the machine this book's outputs were captured on: its network goes through an HTTPS proxy whose
# certificate containers don't trust. This builder is the official image plus that certificate and proxy, passed to
# the chapter's Dockerfile with --build-arg BUILDER=… and built with --network host. Readers don't need it.
FROM rust:1.97-slim-trixie
COPY ca-bundle.crt /usr/local/share/ca-certificates/agent-proxy.crt
RUN update-ca-certificates > /dev/null
ARG HTTPS_PROXY
ENV HTTPS_PROXY=${HTTPS_PROXY} https_proxy=${HTTPS_PROXY} \
    SSL_CERT_FILE=/etc/ssl/certs/ca-certificates.crt CARGO_HTTP_CAINFO=/etc/ssl/certs/ca-certificates.crt
