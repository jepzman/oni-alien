#!/bin/bash
# usage: ch02_run.sh <script.sql>   starts Ana and Bruno at the same moment
for who in Ana Bruno; do
  PGOPTIONS="-c lab.buyer=$who" psql -q -f "$1" 2>&1 | sed "s/^/[$who] /" &
done
wait
