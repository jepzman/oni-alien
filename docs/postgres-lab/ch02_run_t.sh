#!/bin/bash
# like ch02_run.sh, but prints how long each session took
for who in Ana Bruno; do
  ( s=$(date +%s.%N); PGOPTIONS="-c lab.buyer=$who" psql -qAt -f "$1" 2>&1 | sed "s/^/[$who] /"; e=$(date +%s.%N); printf "[%s] took %.1f s\n" $who $(echo "$e - $s" | bc) ) &
done
wait
