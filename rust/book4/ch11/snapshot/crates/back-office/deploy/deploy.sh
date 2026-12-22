#!/bin/sh
# Book 3, chapter 24 · deploys the back office on the Compose server (chapter 21), or rolls it back.
#   ./deploy.sh IMAGE       pull IMAGE, migrate with it, put the server on it, and check that the new build
#                           answers; if it doesn't, put the previous image back and fail
#   ./deploy.sh --rollback  put the previous image back, without migrating
# CI runs it over SSH (deploy/authorized_keys.example). ./release holds the image in service, as Compose's
# IMAGE; ./releases lists every image deployed, newest last.
set -eu
cd "$(dirname "$0")"

# ANCHOR: check
# The image's commit label (chapter 20's Dockerfile), and whether /health, through Caddy, answers with it.
revision() { docker image inspect -f '{{index .Config.Labels "org.opencontainers.image.revision"}}' "$1"; }
answers() {
    for _ in $(seq "${DEPLOY_WAIT:-60}"); do
        running=$(curl -s -D - -o /dev/null http://127.0.0.1:8080/health | tr -d '\r' |
            sed -n 's/^back-office-version: //Ip')
        [ "$running" = "$1" ] && return 0
        sleep 1
    done
    return 1
}
# ANCHOR_END: check

# Puts the server on an image, and records it in ./release. The database keeps running, and so does Caddy
# (started here on the first deploy).
serve() {
    printf 'IMAGE=%s\n' "$1" > release
    docker compose --env-file release up -d --no-deps back-office caddy 2> /dev/null
}

# ANCHOR: deploy
deploy() {
    new=$1
    previous=$(sed -n 's/^IMAGE=//p' release 2> /dev/null || true)
    docker image inspect "$new" > /dev/null 2>&1 || docker pull -q "$new" > /dev/null
    # Migrations first, with the new image, while the old server runs: so every migration must leave a schema
    # the old code still works with (add tables, columns and indexes; drop old ones a release later).
    printf 'IMAGE=%s\n' "$new" > release.next
    docker compose --env-file release.next run --rm migrate > /dev/null 2>&1 ||
        { echo "the migrations failed: the server is still on ${previous:-nothing}"; rm release.next; exit 1; }
    rm release.next
    serve "$new"
    if answers "$(revision "$new")"; then
        echo "$new" >> releases
        echo "deployed $new ($(revision "$new"))"
    elif [ -n "$previous" ]; then
        echo "$new didn't answer: rolling back to $previous"
        serve "$previous"
        answers "$(revision "$previous")" && echo "back on $previous"
        exit 1
    else
        echo "$new didn't answer, and there is no earlier release"
        exit 1
    fi
}
# ANCHOR_END: deploy

# ANCHOR: rollback
rollback() {
    [ "$(wc -l < releases 2> /dev/null || echo 0)" -ge 2 ] || { echo "no earlier release to go back to"; exit 1; }
    previous=$(tail -n 2 releases | head -n 1)
    # No migration: the old code runs on the newer schema, because migrations only ever add (see deploy).
    serve "$previous"
    answers "$(revision "$previous")" || { echo "$previous didn't answer either"; exit 1; }
    sed -i '$d' releases
    echo "rolled back to $previous"
}
# ANCHOR_END: rollback

# The argument comes from CI, through SSH: refuse anything but an image name.
case "${1:-}" in
    --rollback) rollback ;;
    "" | -* | *[!A-Za-z0-9/:@._-]*) echo "usage: deploy.sh IMAGE | --rollback" >&2; exit 2 ;;
    *) deploy "$1" ;;
esac
