#!/bin/bash
# runs every lab in book order and saves its output in out/
cd /var/tmp/pglab
q() { sed "s#/var/tmp/pglab#~/pglab#g"; }
c1() { { ps -o pid,args -u postgres | grep -E "postgres" | grep -v -E "grep|ps -o" ; } 2>&1 | q > out/ch01_ps.txt
       { ls $PGDATA; } > out/ch01_ls.txt
       psql -f lab/ch01.sql 2>&1 | grep -v NOTICE > out/ch01_a.txt
       { ls -l $PGDATA/base/16384/$(psql -Atc "select relfilenode from pg_class where relname='seats_demo'") | awk '{print $5, "bytes"}'; psql -f lab/ch01b.sql;
         psql -c "select pg_sleep(2)" >/dev/null & sleep 1; ps -o pid,args -u postgres | grep "postgres: postgres"| grep -v grep; wait; } 2>&1 | q > out/ch01_b.txt; }
c2() { psql -q -f lab/ch02_setup.sql 2>&1 | grep -v NOTICE
       { lab/ch02_run.sh lab/ch02_naive.sql; psql -c "select event_id, seat, buyer from seat_sales order by buyer"; } 2>&1 | sed 's#psql:lab/[a-z0-9_.]*:[0-9]*: ##' > out/ch02_naive.txt
       psql -f lab/ch02_addcon.sql 2>&1 | grep -v NOTICE > out/ch02_addcon.txt
       { psql -q -f lab/ch02_fix.sql; lab/ch02_run.sh lab/ch02_safe.sql; psql -c "select event_id, seat, buyer from seat_sales"; } 2>&1 > out/ch02_safe.txt
       { psql -q -f lab/ch02_holds_setup.sql 2>&1 | grep -v NOTICE; lab/ch02_run_t.sh lab/ch02_claim_wait.sql; psql -c "select * from seat_holds order by seat"; } 2>&1 > out/ch02_wait.txt
       { psql -q -f lab/ch02_holds_setup.sql 2>&1 | grep -v NOTICE; lab/ch02_run_t.sh lab/ch02_claim_skip.sql; psql -c "select * from seat_holds order by seat"; } 2>&1 > out/ch02_skip.txt
       { for iso in "READ COMMITTED" "REPEATABLE READ"; do echo "== $iso"; psql -q -f lab/ch02_cap_setup.sql 2>&1 | grep -v NOTICE; lab/ch02_run_iso.sh "$iso"; psql -Atc "select remaining from capacity" | sed "s/^/remaining: /"; done; } 2>&1 > out/ch02_iso.txt; }
c3() { psql -q -f lab/ch03.sql 2>&1 | grep -v NOTICE | sed 's#psql:lab/[a-z0-9_.]*:[0-9]*: ##' > out/ch03.txt; psql -f lab/ch03b.sql > out/ch03b.txt 2>&1; }
c4() { psql -q -f lab/ch04.sql 2>&1 | grep -v NOTICE | sed 's#psql:lab/[a-z0-9_.]*:[0-9]*: ##' > out/ch04.txt; }

c5() { psql -q -f lab/ch05_load.sql 2>&1 | grep -v NOTICE | sed 's#psql:lab/[a-z0-9_.]*:[0-9]*: ##' > out/ch05_load.txt
       psql -f lab/ch05a.sql 2>&1 > out/ch05a.txt
       psql -f lab/ch05b.sql 2>&1 | grep -v NOTICE > out/ch05b.txt; }
c6() { psql -f lab/ch06.sql 2>&1 > out/ch06.txt
       psql -f lab/ch06b.sql 2>&1 | grep -v NOTICE > out/ch06b.txt
       psql -f lab/ch06c.sql 2>&1 | grep -v NOTICE > out/ch06c.txt; }
c7() { bash lab/ch07.sh > out/ch07.txt 2>&1; psql -f lab/ch07b.sql > out/ch07b.txt 2>&1
       PGOPTIONS="-c random_page_cost=1.1" pgbench -n -c 1 -T 5 -f lab/joined.sql | grep -E "latency|tps" > out/ch07c.txt; }
c8() { psql -f lab/ch08.sql 2>&1 | grep -v "^Time" > out/ch08.txt; psql -f lab/ch08b.sql 2>&1 > out/ch08b.txt; }
"$@"
