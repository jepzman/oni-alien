#!/bin/bash
for who in Ana Bruno; do
  psql -qAt -v iso="$1" -f lab/ch02_cap.sql 2>&1 | tr '\n' ' ' | sed "s/^/[$who] /; s/\$/\n/" &
done
wait
