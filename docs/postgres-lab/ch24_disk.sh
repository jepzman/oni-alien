# Disk-full drill on a throw-away cluster whose whole volume is a 160 MB tmpfs. Run as root (mount), the cluster runs as postgres.
V=/var/tmp/pglab/small; BIN=/usr/lib/postgresql/16/bin
pg() { runuser -u postgres -- env PGPORT=5444 PGHOST=/tmp "$@"; }
umount $V 2>/dev/null; mkdir -p $V; mount -t tmpfs -o size=160m tmpfs $V; chown postgres $V
pg $BIN/initdb -D $V/data -A trust >/dev/null
pg $BIN/pg_ctl -D $V/data -o "-p 5444 -k /tmp" -l $V/server.log start -w >/dev/null
echo "== 1. before the trouble: a 20 MB ballast file: it does nothing but hold space on the same volume"
dd if=/dev/zero of=$V/ballast.dat bs=1M count=20 status=none; df -h $V | tail -1 | awk '{print "volume: "$2" total, "$3" used, "$4" free"}'
echo "== 2. a table grows until the volume is full"
pg psql -qd postgres -c "create table filler(id bigserial, pad text)"
for i in $(seq 1 40); do
  out=$(pg psql -qd postgres -c "insert into filler(pad) select repeat('x',500) from generate_series(1,20000)" 2>&1) || { echo "insert $i failed:"; echo "$out" | head -2 | sed 's/^/   /'; break; }
done
df -h $V | tail -1 | awk '{print "volume: "$3" used, "$4" free ("$5" full)"}'
echo "== 3. what the server says"
grep -E "PANIC|FATAL|ERROR.*space|could not|No space" $V/server.log | head -3 | sed 's/^[0-9-]* [0-9:.]* [A-Z]* \[[0-9]*\] /   /'
pg $BIN/pg_ctl -D $V/data status | head -1
echo "== 4. the fix: delete the ballast, then check and restart"
rm $V/ballast.dat
pg $BIN/pg_ctl -D $V/data -o "-p 5444 -k /tmp" -l $V/server.log restart -w >/dev/null 2>&1; pg $BIN/pg_ctl -D $V/data status | head -1
pg psql -Atd postgres -c "select 'rows in filler: '||count(*) from filler"
pg psql -qd postgres -c "drop table filler"; pg psql -Atd postgres -c "checkpoint" >/dev/null
df -h $V | tail -1 | awk '{print "volume after dropping the table: "$3" used, "$4" free"}'
pg $BIN/pg_ctl -D $V/data stop -m fast >/dev/null; umount $V
