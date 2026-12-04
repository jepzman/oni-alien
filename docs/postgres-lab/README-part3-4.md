# Labs for chapters 9–16

Run order and where each output was captured (all run for real on PostgreSQL 16.15, PgBouncer 1.22.0, 4-core container, lab in /var/tmp/pglab, postgres user, port 5433):

| Chapter | Scripts | Output files (out/) |
|---|---|---|
| 9 Locks | ch09_run.sh, ch09_deadlock.sh, ch09_* | ch09_a/b/c |
| 10 Vacuum | ch10a.sql, ch10b.sql, ch10c.sh, ch10d.sql | ch10a–d |
| 11 Pooling | ch11.sh, ch11_pid.sh, ch11_tickets.sql, pgbouncer.ini, pgbouncer-userlist.txt | ch11a, ch11b |
| 12 Config | ch12a.sql (settings), ch12b.sql + ch12b.sh (reload / pending_restart / per-role), ch12c.sql (work_mem) | ch12a, ch12b, ch12c |
| 13 Backups | ch13a.sh (dump/restore), ch13b_setup.sh (archiving; restarts server) | ch13a, ch13b_setup |
| 14 Restores | ch14.sh (PITR drill), ch14b.sh (verifybackup, amcheck), ch14c.sh (repair) | ch14, ch14b, ch14c |
| 15 Replication | ch15.sh | ch15 |
| 16 Security | ch16a.sql, ch16b.sql, ch16_cleanup.sql (ch16_run.sh runs all three) | ch16a, ch16b |

Gotchas: outputs must be redirected by root *outside* `su postgres -c` (the out/ dir is root-owned); ch14 needs ch13b_setup first (archive_mode on) and a fresh base backup; ch14c needs ch14's restored copy in /var/tmp/pglab/restore; ch16 scripts create roles, so run ch16_cleanup.sql first when re-running.
Not run: pgBackRest/Barman/WAL-G, synchronous replication, pg_rewind, logical replication, TLS, pg_hba changes, pgaudit (not installed), replication-conflict cancellation, abandoned-slot disk fill, pg_checksums, any provider feature.

## Chapters 17–25 (added later the same day)

| Chapter | Scripts | Output files (out/) |
|---|---|---|
| 17 Migrations | ch17_setup.sql, ch17a.sql, ch17b.sh, ch17c.sh (+ ch17c_writer.sql) | ch17a, ch17b, ch17c |
| 18 Upgrades | ch18a.sh (pg_upgrade, 16 to 16), ch18b_setup.sh, ch18b.sh, ch18b_cleanup.sh (logical replication; restarts the primary with wal_level=logical, reset afterwards) | ch18a, ch18b_setup, ch18b |
| 19 Partitioning | ch19_setup.sql, ch19a.sql, ch19b.sql, ch19c.sql, ch19d.sql, ch19_cleanup.sql | ch19a–d |
| 20 Splitting | ch20_setup.sh, ch20a.sql, ch20b.sh, ch20_cleanup.sh | ch20_setup, ch20a, ch20b |
| 22 Monitoring | ch22_pack.sql, ch22.sh | ch22 |
| 23 Capacity | ch23_purchase.sql, ch23.sh, ch23b.sql | ch23, ch23b |
| 24 Incidents | ch24_disk.sh (root; mounts a tmpfs), ch24a.sh, ch24b.sh, ch24c.sh | ch24_disk, ch24a–c |
| 25 Capstone | ch25_readiness.sql, ch25_fixes.sql, ch25_revert.sql | ch25_before, ch25_after |

Notes: only PostgreSQL 16 was installable (the PGDG repository was blocked, and binaries from elsewhere were not used), so ch. 18 upgrades 16 to 16 and says so. Ch. 21 has no lab and no prices; its provider facts were checked by web search on 2026-12-03 and cells that could not be confirmed say "check". In ch. 24, wraparound itself was not reproduced (only age, horizon holders and freezing). Not run in 17–25: Flyway/Liquibase/Alembic, `DETACH ... CONCURRENTLY`, pg_partman, pg_rewind, a reverse subscription, sagas, CDC, Prometheus/exporters, auto_explain, any provider feature. build.py now also copies `appendix-*.html`.
