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
