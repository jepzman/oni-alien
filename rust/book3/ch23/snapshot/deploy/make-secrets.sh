#!/bin/sh
# Book 3, chapter 22 · makes the Compose deployment's secrets: random passwords, and the database URLs built from
# them. Run once; keep ./secrets out of version control and out of images. The folder is private to its owner;
# the files inside are readable, because Compose mounts them into containers whose processes run as other users
# (postgres, and the back office's non-root user 65532).
# ANCHOR: make_secrets
set -eu
mkdir -p secrets && chmod 700 secrets
for name in postgres_password owner_password app_password; do
    [ -s "secrets/$name" ] || head -c 24 /dev/urandom | base64 | tr -d '/+=' > "secrets/$name"
done
printf 'postgres://back_office_owner:%s@db/back_office' "$(cat secrets/owner_password)" > secrets/owner_database_url
printf 'postgres://back_office_app:%s@db/back_office' "$(cat secrets/app_password)" > secrets/app_database_url
chmod 444 secrets/*
# ANCHOR_END: make_secrets
