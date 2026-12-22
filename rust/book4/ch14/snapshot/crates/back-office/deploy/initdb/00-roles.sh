#!/bin/sh
# Book 3, chapters 21 and 22 · run by the postgres image once, when its data volume is first created: makes the
# owner and app roles and the database (roles.sql), with the passwords from the mounted secrets.
set -e
psql -v ON_ERROR_STOP=1 -U postgres -v database=back_office \
     -v owner_password="$(cat /run/secrets/owner_password)" -v app_password="$(cat /run/secrets/app_password)" \
     -f /roles.sql
