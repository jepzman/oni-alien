#!/usr/bin/env bash
# Lab 20, part 2: where do the series come from? promtool reads the Friday data directory (Lab 10, with the recording rules of the same lab) and ranks them.
# Usage: bash ch20_cardinality.sh /path/to/promtool pdata
OUT=$($1 tsdb analyze $2 2>&1)
echo "$OUT" | grep -E "^Total Series"
echo; echo "$OUT" | sed -n '/^Highest cardinality labels/,/^$/p' | sed '/^$/d'
echo; echo "$OUT" | sed -n '/^Highest cardinality metric names/,/^$/p' | sed '/^$/d'
