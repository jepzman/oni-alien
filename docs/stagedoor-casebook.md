# Stagedoor casebook

The running story of Series 3's second group of handbooks (Handbook 3 onwards). **Approved by the owner on
2026-11-27.** Larder stays with Handbooks 1–2 and the notebooks; nothing here may borrow Larder's people or facts.

Every fact a chapter adds goes here, book by book, with its chapter. Before writing a chapter, read this file; after
writing one, add what it made canon. Dates are checked against a calendar (weekday stated where it matters).

## 1. The company

**Stagedoor** sells tickets for small and mid-sized music venues, based in **Lisbon**. Venues sell through it; fans buy
on the web and in the app; door staff scan tickets on phones. Traffic is calm for weeks and then explodes for ten
minutes when a popular show goes on sale ("an on-sale"), so every layer is tested at once.

Domain names use the reserved `.example` TLD: `stagedoor.example` (site and API at `tickets.stagedoor.example`,
the door-scanning API at `scan.stagedoor.example`). Public IPs use documentation ranges (`203.0.113.0/24`,
`198.51.100.0/24`).

## 2. People (pronouns are canon; never infer them)

| Who | Pronouns | Role |
| --- | --- | --- |
| **Joana Matos** | she/her | co-founder and CEO; ran a venue's box office for eight years |
| **Leonor Ferreira** | she/her | co-founder and CTO; wrote the first version and built the first server in 2023 |
| **Rafaela Costa** | she/her | first operations engineer, joins **Mon 5 Jan 2026** from a hosting company; the patient mentor |
| **Tiago Neves** | he/him | junior developer, joins **Mon 2 Feb 2026** straight from university; the reader's stand-in |
| **Sasha Petrova** | she/her | backend lead since 2025; owns the ticketing service and the database schema |
| **Marco Antunes** | he/him | contractor in 2024; built the door-scanning API; left in Nov 2024, but his account and key remained (Handbook 3, ch. 4 and 16) |
| **Diogo Ramos** | he/him | Fans team lead (web, app API, accounts, notifications); joined 2025 as a web developer and built the fan app's API (Handbook 4) |
| **Inês Carvalho** | she/her | Venues team lead (venue tools, posters, payouts, reports); joined 2027 from a bank's payments team (Handbook 4) |
| **Javier Ortega** | he/him | Door team lead; joined in Madrid in 2027 for the Spain launch; took over the door-scanning API Marco built (Handbook 4) |

## 3. Company arc

| When | What | Book |
| --- | --- | --- |
| Mar 2023 | Leonor rents one Debian server (`door-1`) and runs everything on it: the Python (FastAPI) app, nginx, PostgreSQL | background |
| 2025 | three servers at Atlantica Hosting (fictional, Lisbon); 600 venues in Portugal; 9 engineers | background |
| Jan–Nov 2026 | Rafaela and Tiago arrive; the servers are understood, fixed and made boring | **3 Linux** |
| 2027 | move to AWS (eu-west-1, Ireland), everything in Terraform from day one; Spain launch | 5 Terraform |
| 2027–2028 | the seat-hold double sell, locks behind a migration, bloat, RDS, read replicas, major upgrade | 6 PostgreSQL |
| 2028 | containers and EKS for ~25 services; Maré Festival's on-sale (200,000 fans in ten minutes) | 4 Kubernetes |
| 2028–2029 | tracing and SLOs; pipelines, canaries and supply chain | 7, 8 |

Reading order differs from the chronology: each book says where Stagedoor is at its start, and cross-book references
read "Handbook 5 tells how this was built", never "as you saw".

## 4. Handbook 3 · Linux for Cloud Engineers (Jan–Nov 2026)

### The servers (as found on 5 Jan 2026, ch. 1)

All three are virtual servers rented from Atlantica Hosting, on a private network `10.40.0.0/24` behind Atlantica's
load balancer (public address `203.0.113.40`).

| Host | Private IP | Built | OS (Jan 2026) | Size | Runs |
| --- | --- | --- | --- | --- | --- |
| `door-1` | `10.40.0.11` | Mar 2023, by Leonor | Debian 11 "bullseye" (security support ends **31 Aug 2026**, the end of Debian LTS) | 8 vCPU, 32 GB, 1 TB SSD | PostgreSQL 13, the nightly jobs (cron), the reports |
| `door-2` | `10.40.0.12` | Apr 2025 | Ubuntu 22.04 LTS | 4 vCPU, 8 GB, 160 GB | nginx + the app |
| `door-3` | `10.40.0.13` | Apr 2025 | Ubuntu 22.04 LTS | 4 vCPU, 8 GB, 160 GB | nginx + the app |

- `door-1` had been up **401 days** on 5 Jan 2026 (last boot 30 Nov 2024): kernel updates installed, never rebooted into.
- The app (`stagedoor`, Python 3.10, FastAPI under uvicorn) runs on `door-2`/`door-3` **as root**, from
  `/root/stagedoor`, started by hand with `nohup … &`; its output goes to `/root/stagedoor/nohup.out` (6.1 GB on
  `door-2` on 9 Feb 2026). Config, including the database password, in `/root/stagedoor/.env`. `/srv/app` is a
  symlink to `/root/stagedoor` that nginx's config refers to (ch. 3).
- The **root password** has been pinned in the team chat's `#ops` channel since 2023; everyone logs in as root (ch. 1).
  Changed and removed from the chat on **Wed 18 Feb 2026** (ch. 4).
- Uploads (venue posters and seating plans) live in `/srv/uploads` on `door-2` and `door-3` (kept in step by an
  `rsync` every five minutes from `door-2`), mode **777** (ch. 4).

### Part I (ch. 1–4)

- **Ch. 1 (Mon 5 Jan 2026):** Rafaela's first day; the inventory of the three servers above; she writes a one-page
  "server card" per host with a small script. Her first rule: nothing changes until it's written down.
- **Ch. 2 (Wed 4 Feb 2026):** Tiago's first week. Joana asks how many fans hit an error at checkout during Friday
  30 Jan's on-sale (Os Lumes at Sala Ribeira, Porto; fictional band and venue). Tiago's `grep 500 | wc -l` on
  `door-2` says **381**; counting the status field with `awk` says **27** failed checkout requests (500/502/504) from
  **26** addresses (one fan failed twice), all between **10:01 and 10:04**; `door-3`'s log is similar. `500` had
  matched the seat-map path `event=4500` and two response sizes. The figures are the lab's sample log (`makelog.py`,
  seed 2026, 2,000 lines from 09:58). Rafaela's wiki rule: *before you send a number, show the lines you counted*.
  Sasha's team asks for the app logs of those four minutes (cause not yet told; free for a later chapter).
- **Ch. 3 (week of 9 Feb 2026):** where the app lives (above); the agreed layout, applied over the following weeks:
  code in `/opt/stagedoor/releases/<version>` with a `current` symlink; config in `/etc/stagedoor/stagedoor.env`;
  data in `/var/lib/stagedoor` (uploads move to `/var/lib/stagedoor/uploads`); logs in `/var/log/stagedoor`.
  Releases switch by replacing the `current` symlink atomically (`ln -s … current.new && mv -T current.new current`).
  The 6.1 GB `nohup.out` stays for now: still open by the app (deleting it would free nothing).
- **Ch. 4 (Tue 17 – Wed 18 Feb 2026):** Rafaela's search for world-writable directories finds `/srv/uploads` (777)
  with files owned by `marco` among the posters. Fixes: a system user and group `stagedoor` for the app;
  `/var/lib/stagedoor/uploads` owned `stagedoor:www-data`, mode `2750` (setgid), files `640`, app umask `027`, so
  nginx (`www-data`) can read and only the app can write. Personal accounts `leonor`, `rafaela`, `tiago`, `sasha`
  in `sudo`; root password changed and deleted from the chat on 18 Feb. `marco`'s account locked and expired the
  same day (`usermod -L -e 1`). Not found yet: his public key in **root's** `authorized_keys` (ch. 16).
  The app still runs as root until it becomes a systemd service (ch. 6, with `UMask=0027`). The five-minute `rsync` from
  `door-2` to `door-3` now copies `/var/lib/stagedoor/uploads` with `rsync -a`. The new root password is in the
  company password manager, for emergencies only.

### Parts II and III (ch. 5–12), written 2026-11-27

- **Ch. 5 (Thu 26 Feb 2026, 15:10):** the deploy script's `pkill -9 -f uvicorn` kills three checkouts mid-payment;
  three fans charged without tickets, refunded by Joana. New deploy: fail health check → `SIGTERM`, wait 30 s
  (slowest normal checkout ~8 s) → `SIGKILL` only if needed → start → health check → next server (`door-2` first).
- **Ch. 6 (Mon 2 – Wed 4 Mar):** the payouts cron job on `door-1` (03:00) failed from Wed 25 Feb to Sun 1 Mar:
  Leonor reinstalled the report tool with `pip` on Tue 24 Feb (now `/usr/local/bin`); Debian 11's cron `PATH` is
  `/usr/bin:/bin`; errors went to `/var/mail/root`. Replaced by `payouts.service` + `payouts.timer`
  (`OnCalendar=*-*-* 03:00:00 Europe/Lisbon`, `Persistent=true`, full path); alert on failed units. Wed 4 Mar:
  the app becomes `stagedoor.service` (user `stagedoor`, `UMask=0027`, `EnvironmentFile=/etc/stagedoor/stagedoor.env`,
  release `/opt/stagedoor/releases/2026.03.1`); `nohup.out` deleted and the space freed. Deploys: unpack, `mv -T`,
  `systemctl restart`, one server at a time. The app still writes `/var/log/stagedoor/stagedoor.log` at DEBUG.
- **Ch. 7 (Fri 20 Mar, 10:04–10:11):** `door-2`'s disk full: `stagedoor.log` 131 GB (DEBUG since February);
  `door-3` at 97%. Deleting didn't free it; truncated through `/proc/<pid>/fd`. Seven minutes of failed checkouts;
  the tour sold out in forty. Fixes: INFO level, a DEBUG switch that turns itself off after an hour, app logs to
  stdout/journal, journald capped (4 GB, 20 GB kept free), disk alert at 80%. Wiki rule: *every log has an owner, a
  level, a size limit and a destination*.
- **Ch. 8 (Tue 7 – Tue 14 Apr):** unattended-upgrades had been disabled since June 2025 (an automatic update restarted
  the app during an on-sale); ~140 pending updates per web server. Policy (Figure 8.2): security updates daily,
  needrestart `'l'`, no automatic reboots; Tuesdays 05:00 Lisbon maintenance, one server at a time, skipped on on-sale
  days. 14 Apr: `door-1` rebooted after 500 days. Decision: a **new database server on Ubuntu 24.04**, built from a
  checklist by end of August 2026, data moved to it (Handbook 6 tells the database side); not an in-place upgrade.
- **Ch. 9 (Fri 8 May, 10:02):** alert “door-1 load average 14.2” (8 vCPU); CPUs 30% busy, I/O wait > 50%, ~10
  threads in `D`: a weekly full backup timer `OnCalendar=Fri 08:00` (UTC; 09:00 Lisbon in summer) ran into the 10:00
  on-sale, taking 80 min instead of 40. Stopped at 10:05; moved to `Sun 04:00 Europe/Lisbon` with `Nice=10`,
  `IOSchedulingClass=idle`; load alert replaced by CPU-busy and I/O-wait alerts. Handbook 6: back up from a replica.
- **Ch. 10 (Fri 5 Jun, 10:12, 40 s outage):** the kernel OOM-killed a PostgreSQL backend (19 GB RSS) running an
  analyst's settlement report with `work_mem` set to 4 GB; PostgreSQL restarted all connections and ran crash
  recovery. 32 GB, no swap, 8 GB shared buffers, ~200 connections. Fixes: a report role with `work_mem` 64 MB and a
  statement timeout, reports outside on-sales, an 8 GB swap file on `door-1`, postmaster `OOMScoreAdjust=-1000`,
  alert on `MemAvailable` < 10%. Handbook 6: a read replica for reports.
- **Ch. 11 (Thu 25 Jun, 14:20–15:05):** `door-2` uploads fail with “No space left on device” at 61% used: inodes
  exhausted by 9.8 million thumbnails in `/var/cache/stagedoor/thumbs` (~10 million inodes on the 160 GB ext4 root).
  Fixes: delete thumbnails unused for 30 days (nightly timer), three standard sizes instead of one per device,
  inode alert at 80%. Same week: Atlantica grows `door-1`'s disk from 1 TB to 1.5 TB; `growpart` + `resize2fs`
  online. The new database server will keep data on its own volume.
- **Ch. 12 (Fri 10 Jul, 10:00:38–10:07):** biggest on-sale yet (a stadium date); nginx on `door-2` hits errno 24
  and “768 worker_connections are not enough” (soft limit 1024 per worker). Fixed live, then properly: `LimitNOFILE=65536`
  drop-ins for nginx and `stagedoor.service`, `worker_rlimit_nofile 65536`, `worker_connections 8192`,
  `listen … backlog=4096`, keep-alive to the app; alerts on `TcpExtListenOverflows` and descriptors per worker. Sold
  out at 10:31. Joana's question leads to load tests before big on-sales, against a copy of the servers.

### Part IV (ch. 13–16), written 2026-11-27

- **Ch. 13 (Mon 24 – Thu 27 Aug 2026):** the new database server **`door-4`** (Ubuntu 24.04, `10.40.0.14`), built
  from Rafaela's checklist. Internal name `db.stagedoor.internal` (internal DNS zone `stagedoor.internal`). Dry run
  on Mon 24 Aug: `door-2` refused (PostgreSQL on `127.0.0.1:5432` only; fixed with
  `listen_addresses = 'localhost, 10.40.0.14'` and `pg_hba.conf` for the two web servers); `door-3` connected to the
  old `10.40.0.11` because of a 2025 `/etc/hosts` line (Leonor, during a DNS outage). Rule: *internal names live in
  DNS, and nowhere else*. Move Thu 27 Aug 23:00–01:30; `door-1` read-only until Mon 31 Aug, then switched off.
- **Ch. 14 (Sun 13 Sep 2026, 18:40–19:20):** `scan.stagedoor.example`'s certificate (commercial CA, bought by Marco
  in 2024, renewed by hand by Leonor in Sep 2025) expired at 17:59 Lisbon (`notAfter=Sep 13 16:59:00 2026 GMT`);
  reminders went to Marco's bouncing address. Door staff at two Lisbon venues checked names by hand. Let's Encrypt
  certificate in place at 19:05, queues gone by 19:20. After: certbot for every public name (timer, reload hook,
  copy to the other web server), external expiry check alerting 21 days ahead, supplier contacts → `ops@`.
- **Ch. 15 (Tue 6 – Thu 15 Oct 2026):** a security assessment (for a group of twelve venues) reports every port on
  every server reachable from the web servers, incl. SSH everywhere and a forgotten metrics exporter on `door-4:9100`.
  Thu 8 Oct: nftables default-deny rulesets per role in Git (web: 80/443 from anywhere, SSH from the **office VPN**;
  `door-4`: PostgreSQL from the web servers, SSH from the VPN), rolled out with an automatic undo; exporter removed
  (a push agent replaces it). Retest 15 Oct clean. In AWS each becomes a security group too (Handbook 5).
- **Ch. 16 (Mon 19 Oct 2026):** root's `authorized_keys` on `door-2`/`door-3` held `leonor@macbook` (2023),
  `deploy@old-ci` (CI switched off 2025) and `marco@contractor-laptop` (Apr 2024); `PermitRootLogin` allowed keys;
  password SSH was still on (thousands of guesses a day). All root keys removed; drop-in: no root, no passwords,
  `AllowGroups ssh-users`, `LogLevel VERBOSE`; personal keys with passphrases; SSH only from the VPN, `door-2` as
  jump host for `door-4`. Local logs went back four weeks: no use of Marco's key found; earlier use unknowable.
  Auth logs now shipped with a year's retention. Plan: short-lived SSH certificates, or Session Manager after the
  move to AWS. Leaver checklist gains: keys in every account, supplier contacts, certificates.

### Parts V and VI (ch. 17–21), written 2026-11-27

- **Ch. 17 (Thu 22 Oct 2026, 03:15–07:40):** the nightly release clean-up timer (`stagedoor` user, working directory
  `/var/lib/stagedoor`; a typo in the unit's variable name left `RELEASES_DIR` unset) ran `cd $RELEASES_DIR` →
  failed → `ls -t | tail -n +6 | xargs rm -rf` in `/var/lib/stagedoor`, deleting `uploads` and `exports`. Restored
  from `door-3` (rsync without `--delete`; `door-3`'s timer has a random delay) by 07:40; exports regenerated.
  Uploads now backed up nightly to Atlantica's object storage. Rules: strict mode + `${VAR:?}`, dry runs, ShellCheck
  in CI blocking merges, failed-unit alerts.
- **Ch. 18 (Thu 29 Oct – Thu 12 Nov):** the assessment's remaining seven findings. Baseline written three ways
  (checklist, `baseline.yaml` checked with `cloud-init schema` in CI, a build script). Sandbox drop-ins:
  `stagedoor.service` 9.2 → 1.5, nginx 9.6 → 4.1. auditd for sudoers, SSH config, firewall, root commands; shipped.
  A leftover FTP server removed from `door-3`. Lynis on `door-2`: 58 → 81. Findings closed 12 Nov.
- **Ch. 19 (Thu 5 Nov):** the app's first container image (Sasha's team, for laptops, later the cloud): shell-form
  `CMD` → 10 s stops and 137; ~4,000 zombie PDF-helper processes after a load test. Fixed: exec form, `tini`
  entrypoint, non-root, read-only root, uploads on a volume. Decision: the payment service must not share a kernel
  with other services; on AWS it gets its own VMs or Fargate (Firecracker).
- **Ch. 20 (Fri 13 Nov, 19:40–19:52):** Tiago's first solo on-call: event pages at 10 s. `first5.sh`: `door-2`'s data
  disk 94% busy, queue 30, I/O wait 40%, `find` in `D` from `thumbs-cleanup.service`, made hourly by Sasha's team on
  Thu 12 Nov. Stopped at 19:48 (pages 280 ms); 20:00 on-sale fine. Timer back to nightly 03:30 Lisbon with `Nice=10`
  and `IOSchedulingClass=idle`; the app deletes a poster's thumbnails when the poster changes.
- **Ch. 21 (Thu 19 – Thu 26 Nov):** `door-5` (Ubuntu 24.04, replacing `door-2`, whose 22.04 support ends April 2027)
  built at Atlantica by `build-web.sh` in four minutes; second run changes nothing. Drill Tue 24 Nov at 3× July's
  peak: 3% failures, cause uvicorn started with `--backlog 64` from a 2023 config; release 2026.11.2 fixed it; second
  drill clean. Crash drill: one app process per server = a 2-second outage per crash; `door-5` joins `door-3` behind
  Atlantica's load balancer (health check removes a server in 1 s). `door-2` switched off Thu 26 Nov. Next: AWS in
  2027 (Handbook 5) with the same baseline as Terraform and images. Not yet in the script: auditd, log shipping,
  certificates (certbot on `door-3`), monitoring, uploads sync and backups, the data volume.

### Promised for later chapters (keep consistent)

- Ch. 5: a deploy kills requests mid-checkout (uvicorn killed with `kill -9` by the deploy script).
- Ch. 6: the app becomes a systemd service as user `stagedoor`; the nightly payouts report on `door-1` (cron, 03:00)
  works by hand but not from cron (PATH); replaced by a timer.
- Ch. 7: the on-sale night the disk filled with logs (`nohup.out`, no logrotate for the app).
- Ch. 8: `door-1`'s Debian 11 support ends 31 Aug 2026; plan its replacement.
- Ch. 10: a report on `door-1` during a sale; the OOM killer kills PostgreSQL.
- Ch. 12: "too many open files" at nginx in the first ten minutes of a big on-sale.
- Ch. 14: a certificate that expired on a Sunday.
- Ch. 16: Marco's key in root's `authorized_keys`; password and root SSH login switched off.
- Ch. 21: servers rebuilt from a checklist and a script, ready for the move to AWS (Handbook 5).

## 5. Handbook 4 · Kubernetes in Practice (2028)

Plan and the full episode list: `docs/HANDOFF-handbook-4-kubernetes.md` §3 (approved 2026-12-01). Facts below are
canon once a chapter is written.

### Where Stagedoor is in January 2028

On AWS since 2027 in eu-west-1, built with Terraform (Handbook 5 must match); Spain live since 2027. About **25
services** on **ECS** (Fargate for most; payouts and reports on a few EC2 instances). Four product teams and a
platform group:

| Team | Owns | Lead |
| --- | --- | --- |
| Checkout | ticketing, seat holds, the waiting room | Sasha Petrova |
| Fans | web, app API, accounts, notifications | Diogo Ramos |
| Venues | venue tools, posters, payouts, reports | Inês Carvalho |
| Door | `scan.stagedoor.example`, the door app's API | Javier Ortega |
| Platform | AWS, Terraform, the clusters | Rafaela Costa (lead); two people in Jan 2028; Tiago Neves joins Mon 6 Mar 2028 |

### Part I (ch. 1–3), written 2026-12-01

- **Ch. 1 (Fri 10 Dec 2027 → Tue 11 Jan 2028):** on-sale of a sold-out tour at 10:00 on Fri 10 Dec 2027: queue full
  in 90 s; ECS added checkout tasks after 3 minutes of high CPU, plus ~1 minute to start; six minutes of slow or
  failed checkouts; sold out at 10:19. Review also found 25 near-identical task definitions and pipelines, payouts
  fighting an on-sale for capacity in November 2027, no shared way to give services permissions, secrets or
  dashboards. Decision record (Tue 11 Jan 2028): **move to EKS**, staging first, then posters (Venues), ticketing
  last; platform group grows to three (Tiago in March); ECS kept until each service has run on EKS through an
  on-sale; **payment service stays on ECS Fargate** (own kernel, Handbook 3 ch. 19). Review after Maré Festival's
  on-sale: checkout scaled before the queue filled, no team waited more than a day on the platform group, cluster on
  a version in standard support. Sasha signed the options section. Cost model (`platformcost.py`): ECS 49.5
  engineer-days a year, EKS 49.5 (42 platform + 7.5 service) plus $1,752 in fees for two clusters.
- **Ch. 2 (February 2028):** Tiago, still on the Venues team, fixes the **posters** image (thumbnails of venue
  posters): was 731 MB to download / 2.3 GB on disk, full `python:3.12`, `COPY . .` with 300 MB of test posters,
  root, shell-form `CMD` (10 s stops, exit 137), tag `latest`. Now 55 MB / 225 MB: multi-stage, `python:3.12-slim`,
  `.dockerignore`, user **10001**, read-only root, exec form, `/healthz`, stops in under half a second. Tags
  `YYYY.MM.n` (first: `2028.02.1`), ECR repositories with immutable tags, deployments by digest. Rafaela's image
  checklist for every service that moves (base from an approved list, `.dockerignore`, multi-stage, numeric non-root
  user, read-only root, exec form + `SIGTERM` + `tini` if children, `/healthz`, unique immutable tag and digest, no
  critical findings with a fix).
- **Ch. 3 (Mon 6 – Wed 8 Mar 2028):** the **staging EKS cluster** was built by Rafaela in February 2028 with
  Terraform; posters already runs there. Tiago joins the platform group Mon 6 Mar. Wed 8 Mar: practising, he deletes
  the posters pods with `kubectl` pointed at **staging** (current context since the morning); they're replaced in
  seconds; Inês asks why posters on staging restarted. Fixes: context and namespace in everyone's prompt; contexts
  named `staging`, `laptop`; scripts always pass `--context`; production (when it exists) not in everyday
  kubeconfigs, reached by assuming a separate role (ch. 17).

### Part II (ch. 4–8), written 2026-12-01

- **Ch. 4 (Tue 14 Mar 2028, 11:20; rerun Thu 16 Mar):** Checkout's first load test on staging EKS (six pods).
  Rafaela throttles the staging database; checkout's liveness probe called `/health`, which queried the database with
  a 1 s timeout: all six pods restarted, then CrashLoopBackOff; database back at 11:24, checkout four minutes later.
  Fix: `/livez` (no I/O), `/readyz` (warm-up, shutdown), database health as a metric and alert; startup budget
  120 s, liveness 3 × 10 s with a 3 s timeout, readiness out within ~10 s; every service a 5 s `preStop` pause and a
  grace period sized from its slowest request. Image checklist gains: *liveness never checks a dependency*.
- **Ch. 5 (Thu 13 Apr 2028):** the **production EKS cluster** went live in April 2028; posters is its first
  production service (that day). 14:05 posters `2028.04.2` deployed; pipeline only ran `kubectl apply` (green);
  `maxUnavailable: 50%` (copied from an example) removed two of four pods; new pods crash-looped on a missing
  storage-bucket setting; noticed 14:14 (slow thumbnails), `rollout undo` 14:17, re-released 15:00 with the setting.
  Platform defaults since: `maxUnavailable: 0`, `maxSurge: 25%`, `minReadySeconds: 10`, `progressDeadlineSeconds:
  120`, pipeline runs `kubectl rollout status --timeout=5m`, rolls back, fails and pages the team.
- **Ch. 6 (Wed 19 Apr 2028):** in a pull request from Diogo's Fans team, Javier finds `notifications-secret.yaml`
  (SMTP password, base64) in the repository since March, readable by everyone incl. two contractors. Password
  changed within the hour, file removed from history; secret scanner on every repository. Secrets in AWS Secrets
  Manager under `stagedoor/<service>/<name>`, synced by the External Secrets Operator on both clusters; services read
  secrets from files. Same week: posters' bucket-name ConfigMap change wasn't picked up for two days (env var, no
  rollout); since then ConfigMaps are generated by Kustomize (hashed names), so config changes are rollouts.
- **Ch. 7 (Wed 26 Apr – Fri 5 May 2028):** payouts moved to production EKS as a CronJob (Venues team) on Wed
  26 Apr; it creates transfer orders through the payment provider's API, which executes them at **09:00**. About
  **a thousand venues in two countries** in May 2028. April month-end run Tue 2 May 03:00 Lisbon; at 03:41 its node
  failed a health check and EKS replaced it; the Job's retry started from the first venue: **212 venues** had two
  orders. Found 08:15 by Inês's daily reconciliation report, duplicates cancelled 08:40. By Fri 5 May: idempotency
  key `payout-<period>-<venue>` on every order, paid-marker in the same DB transaction; CronJob with `timeZone:
  Europe/Lisbon`, `concurrencyPolicy: Forbid`, `startingDeadlineSeconds: 3600`, `activeDeadlineSeconds` 3 h, a
  `podFailurePolicy` failing fast on the config-error exit code, alerts on failed or missed runs. Plan: batch on Spot.
- **Ch. 8 (May 2028; Tue 16 May):** event search (Fans team; index on disk) on staging as a StatefulSet, three pods,
  20 GB EBS each. Tue 16 May, staging's node group scaled down to two nodes overnight: `search-1` Pending 40 minutes,
  `volume node affinity conflict` (its volume in eu-west-1b, no node there). Fix: at least one node per zone,
  topology spread (ch. 14), search replicates its index across pods, rebuildable from the database in an hour; default
  StorageClass gp3 + `WaitForFirstConsumer`, tagged with the owning team. Decision record: the **ticketing database
  stays on Amazon RDS** (Handbook 6), as do payments' data and the uploads in S3; review if the number of databases
  outgrows RDS management.

### Part III (ch. 9–12), written 2026-12-02

- **Network canon (Handbook 5 must match):** Stagedoor's VPCs (built 2027 for ECS): **production `10.60.0.0/16`,
  staging `10.61.0.0/16`**, one private `/24` per zone for compute (staging: `10.61.0.0/24` 1a, `10.61.1.0/24` 1b,
  `10.61.2.0/24` 1c). From June 2028 a secondary range **`100.64.0.0/16`** on each VPC with a `/19` pod subnet per
  zone (`100.64.0.0/19` 1a, `100.64.32.0/19` 1b, `100.64.64.0/19` 1c) via VPC CNI custom networking (`ENIConfig`
  per zone); nodes stay in the `/24`s. Production node groups: `m5.large`.
- **Ch. 9 (Tue 9 May 2028; rerun Thu 25 May):** events service (Fans team, event pages) on staging: Service selector
  `app: event`, pods `app: events` → no endpoints, connection errors all afternoon; Tiago finds it Wednesday morning
  with `kubectl get endpointslices`. Platform template generates Deployment and Service from one name; dashboard
  shows Services with zero ready endpoints. Two weeks later (on-sale load test): checkout DNS timeouts calling
  `api.payments.example` (ndots:5, four failed lookups per call). Fixes: checkout `ndots: 2`, provider name with a
  trailing dot, CoreDNS add-on autoscaling, NodeLocal DNSCache. Rerun Thu 25 May: CoreDNS at a fifth of its load,
  no timeouts.
- **Ch. 10 (Wed 24 May 2028 → mid-June):** first services shared one ALB via an IngressGroup; the Fans team's
  annotation changed the group's listen ports; the controller refused the conflicting group; two hours with no
  routing changes for any team. Same week Sasha asks for a 10% canary of the waiting room for Maré. By mid-June:
  CloudFront + AWS WAF → one NLB per cluster → **Envoy Gateway** (platform owns GatewayClass, Gateway, listeners,
  certificates from cert-manager, allowed namespaces; teams own HTTPRoutes). IngressGroup retired service by service.
  `waitingroom-v2` at 10% for two days, then 50%, then 100%. Routes frozen a week before Maré (ch. 16).
- **Ch. 11 (Fri 12 May 2028; rerun late June):** staging load test with node-group max raised to 24 `m5.large`
  (8 per zone): at about the 20th node, pods in eu-west-1a stuck `ContainerCreating`, `failed to assign an IP address
  to container` (`/24` exhausted; ~30 addresses per node with the default warm ENI). Decision: custom networking with
  the secondary range (above); prefix delegation rejected (uses more addresses in small subnets), IPv6 deferred
  (dependencies). New node groups rolled in June, a zone at a time. Rerun reached 24 nodes; alert at 20% free
  addresses per subnet.
- **Ch. 12 (Tue 13 – Fri 16 Jun 2028):** Door team (Javier) preparing `scan-api` for production: every pod could
  reach it, incl. a `debug-shell` pod left in the gateway namespace since the Envoy Gateway migration (ch. 17 explains
  how it got there). First attempt (staging, Tue 13 Jun): default-deny egress broke DNS and the workers' calls;
  second: an OR (extra dash) let the debug pod through. By Fri 16 Jun: default-deny ingress in every application
  namespace on both clusters (created by the platform), AND-form cross-namespace peers (required by admission
  checks, ch. 19), door also denies egress except DNS, its own pods and the database range; VPC CNI network policy
  enforcement on. `matrix.sh` grew into a CI job on kind. Debug pod deleted.

### Part IV (ch. 13–16), written 2026-12-02

- **Ch. 13 (Thu 1 Jun and Fri 9 Jun 2028):** May payouts run OOMKilled at 03:20 (256 MiB limit; ~1,000 venues),
  retries harmless (idempotency keys) but each died the same way until on-call raised the limit at 04:50. Fri 9 Jun:
  checkout's first big on-sale on the production cluster; p99 4 s from 10:01 for 20 minutes; CPU dashboard showed
  ~60% of the 250m limit on average; throttled in over 80% of periods. Fixes: checkout requests 500m / 512 MiB, memory
  limit 512 MiB, no CPU limit (the default pattern for services unless a team shows why not); throttling on every
  dashboard; payouts 768 MiB and batches of 200 venues; LimitRange per team namespace (100m, 128 MiB, no CPU limit) and
  a ResourceQuota.
- **Ch. 14 (Tue 20 – Fri 23 Jun 2028):** Maré readiness review begins in June. Tiago finds all six checkout pods in
  eu-west-1a (two nearly empty nodes added there a week before). By Fri 23 Jun: every service has a zone spread
  constraint (`maxSkew: 1`, `DoNotSchedule`, `nodeTaintsPolicy: Honor`) and a node spread (`ScheduleAnyway`);
  checkout ≥ 6 pods, two per zone; alert on pods Pending > 2 minutes. Priority classes: `stagedoor-critical`
  (100000: checkout, waiting room, gateway proxies), `stagedoor-default` (10000, global default), `stagedoor-batch`
  (1000, `preemptionPolicy: Never`). Batch moves to Spot nodes tainted `workload=batch:NoSchedule`.
- **Ch. 15 (Fri 14 Jul and Fri 28 Jul 2028):** summer tour on-sale Fri 14 Jul 10:00: HPA on CPU (60%) + Cluster
  Autoscaler; replicas grew from 10:01, nodes from 10:04, caught up ~10:06; 9% of checkout attempts failed. Fix:
  KEDA ScaledObject (cron floor from the on-sale calendar: 40 pods from 30 min before to an hour after; plus the
  waiting room's admission rate, one pod per 25 fans/s), same for the waiting room and gateway proxies; **Karpenter**
  replaces the Cluster Autoscaler (on-demand NodePool for services with a CPU limit reviewed before events; Spot
  NodePool tainted for batch); placeholder headroom pods. Rerun Fri 28 Jul (another tour): 40 pods at 09:31, no
  failed checkouts, back to normal size by 11:15.
- **Ch. 16 (Tue 12 – Thu 14 Sep 2028):** Tue 12 Sep 05:00 window: node-group image update with two nodes at a time
  drained four of six checkout pods; ~30 s on two pods, a few hundred failed requests at 05:20. Thu 14 Sep 14:10,
  afternoon presale: Karpenter consolidation evicted two checkout pods. Fixes: a PDB for every multi-replica service
  (`maxUnavailable: 1` or 10%, `unhealthyPodEvictionPolicy: AlwaysAllow`), alert on budgets at 0 for an hour; node
  updates one at a time, via Karpenter drift; Karpenter budgets 10% normally and 0 from 30 min before to 2 h after
  each on-sale (from the calendar); Spot for batch only. **Maré change freeze: Fri 6 Oct to the end of the on-sale on
  Fri 13 Oct 2028** (only fixes approved by Rafaela and Sasha together).

### Part V (ch. 17–21), written 2026-12-02

- **Ch. 17 (Mon 18 – Fri 22 Sep 2028):** first access review of both clusters. ClusterRoleBinding `trial-diogo`
  (cluster-admin for Diogo, created in March for the staging trial, copied to production with the trial's setup);
  Diogo had used it in June to debug a route during the Envoy Gateway migration from the `debug-shell` pod he left in
  the gateway namespace (ch. 12). By Fri 22 Sep: no ClusterRoleBinding names a person; cluster-wide access via the
  platform group's IAM Identity Center permission set and an access entry; team namespaces get a RoleBinding for the
  team's group (developer role in staging; read and logs in production, changes via GitOps); production
  cluster-admin only as break-glass (ticket + approval, at most 2 h, announced automatically). Quarterly review script
  (first version by Diogo).
- **Ch. 18 (Tue 19 – Wed 20 Sep 2028):** Tiago finds two IAM user keys in Secrets: `scan-api` (door) reading a
  signing key from S3 with `AmazonS3FullAccess`, created in June after the move from ECS; notifications (fans) sending
  email via SES with a 2027 key; neither rotated, one in a developer's shell history. Wed 20 Sep: both services on
  Pod Identity (scan-api: read `stagedoor-door-keys/signing/*` only; notifications: SES from one address); keys
  deactivated; CloudTrail showed no outside use. Template: one service account per service,
  `automountServiceAccountToken: false` unless needed, a Pod Identity association when calling AWS; secrets via one
  tag-scoped role (`stagedoor/<namespace>/*`) used by External Secrets; weekly key search; an Organizations policy
  blocks IAM user access keys in workload accounts.
- **Ch. 19 (Mon 18 Sep – Mon 2 Oct 2028):** two weeks of policy audit: **142 violations**; three real exceptions
  (CNI and storage driver in system namespaces; a reporting job needing a writable root filesystem, six-month review).
  From **Mon 2 Oct 2028**: PSA `restricted` enforced in application namespaces; a CEL policy refusing images without
  a digest or tag; Kyverno (three replicas across zones) enforcing team labels, memory limits, images only from
  Stagedoor's ECR, and signatures from the pipeline's KMS key (cosign); the same rules in every pull request's checks.
- **Ch. 20 (Sep 2028; Wed 20 Sep):** both clusters follow a deployment repository through Argo CD (auto-sync, prune,
  self-heal). Wed 20 Sep presale at 14:00: KEDA pre-scaled checkout to 40 at 13:30; Argo CD reverted to the 6 in Git;
  12 minutes of 6↔40; ~2% of the presale's checkout attempts failed. Fix the same afternoon: `replicas` removed from
  manifests of autoscaled workloads, `ignoreDifferences` on `/spec/replicas`, a CI check. Setup: a directory per
  service with overlays per environment, an ApplicationSet per cluster, Helm for third-party software with pinned chart
  versions, promotion to production as a pull request proposed by the pipeline and approved by the owning team;
  rollback = revert; no product-team credentials can change production directly.
- **Ch. 21 (Tue 26 – Fri 29 Sep 2028):** `door-sync` (Door team: ticket lists sent to door scanners ahead of time,
  for venues with no signal) created by `stagedoor new` at 10:05, running in staging at 10:20, admitted first time.
  By Fri 29 Sep the last ECS services moved: **24 of 25 services on EKS**, all but payments (ECS Fargate by design).
  First monthly platform report: median 18 minutes from request to first staging deploy (two days on ECS), every
  service on the current path version, two exceptions with owners. Maré on-sale 18 days away (Fri 13 Oct).

### Part VI (ch. 22–25), written 2026-12-02

- **Ch. 22 (Tue 3 Oct 2028):** Tiago's first on-call week, day two of policy enforcement. 09:22 page: events
  (Fans) rollout `ProgressDeadlineExceeded`; new pod in CrashLoopBackOff, exit 2, `invalid value for CACHE_TTL: '5m'
  (expected seconds)` from a config change that morning; old pods kept serving (`maxUnavailable: 0`). Fixed 09:33
  (`CACHE_TTL: "300"`). After: config validated at start; on-call runbook's first page = the pod-state chart; an
  event exporter added to the platform's add-ons.
- **Ch. 23 (Mon 2 – Wed 4 Oct, Tue 17 Oct 2028):** both clusters on **1.41** (built in March). Upgrade insights flag
  an old pinned third-party metrics exporter chart (applied by Argo CD) using an API 1.42 no longer serves (not
  named). Wed 4 Oct: chart updated in staging 09:00 (renamed metrics port broke a dashboard, fixed 10:30); staging
  control plane 1.42 at 11:00, add-ons by 12:00, nodes by 15:40. Production upgrade moved to **Tue 17 Oct**, after
  Maré, and done that day. Rule: every version; staging within a month of EKS release, production within two.
- **Ch. 24 (Thu 5 – Fri 6 Oct 2028):** first cost report for the production cluster, September: **$861** ($787
  nodes, $73 control plane); $343 idle (mostly memory), each product team using a quarter to a half of its requests.
  Rules agreed Fri 6 Oct: charge requests; control plane, add-ons and idle as shared lines; pre-scale and the zone
  spare as "insurance" owned by the platform group. After Maré: right-sizing per team (Venues first), NodePool open
  to c and m families, multi-arch images then Graviton (batch first), a Savings Plan in January. Report on the 5th.
- **Ch. 25 (Mon 2 – Fri 20 Oct 2028):** readiness review Mon 2 Oct (team leads, Tiago, the payment service's
  owner). Plan: admission 1,000 fans/s; checkout **60 pods (20 per zone)** 09:30–12:00 to survive a zone; budgets 0
  09:30–12:00; freeze Fri 6 Oct to the end of the on-sale. Payment team load test Wed 4 Oct (1,200 checkouts/s); RDS
  connection pool sized for 60 pods. Tabletop Thu 5 Oct (zone impaired 10:04, gone 10:06): zonal shift not enabled
  on production (enabled same day); `nodeTaintsPolicy: Honor` missing on the gateway controller (fixed). Zonal shift
  rehearsed in staging Mon 9 Oct. **Fri 13 Oct**: 60 pods ready 09:34; go at 09:55; 100,000 fans queued by 10:03,
  200,000 by 10:09; payment provider slow 10:07–10:13 → admission 700/s; checkout errors peaked at 0.08%, all
  retried; **sold out 10:24**; back to normal size by 12:20. Tue 17 Oct decision review: all three criteria met
  (two IAM-permission requests in September waited two days: Pod Identity permissions go on the golden path next).
  Fri 20 Oct: the 24 services' ECS definitions deleted; payments stays on ECS Fargate.

## 6. Handbook 5 · Terraform for Teams (2027)

Plan and the full episode list: `docs/HANDOFF-handbook-5-terraform.md` §3 (approved 2026-12-02). Facts below are canon
once a chapter is written.

### Where Stagedoor is at the start (Jan 2027)

Leaving Atlantica Hosting for **AWS eu-west-1 (Ireland)** in 2027. Two AWS accounts, **`stagedoor-prod`** and
**`stagedoor-staging`** (created by hand, from a checklist, because there is no state bucket yet). Human access in
each: an administrator role for the very few who change things (through Terraform) and a read-only role for
everyone else, Leonor included; one **break-glass** exception, Rafaela's, announced in the team channel each time.
**Tiago is a developer on the venue tools team** who spends one day a week with Rafaela on the Terraform (he joins
the platform group only on Mon 6 Mar 2028, Handbook 4).

### Parts I–II (ch. 1–8), written 2026-12-02

- **Ch. 1 (Mon 11 Jan 2027):** Leonor's rule: "The AWS account is born in code. Nothing gets built by clicking,
  including by me." Rafaela's reasons: an unexplained firewall rule on `door-1`, a server set up from one person's
  shell history, a weekend restore. The rule on one page: code by default, read-only console, one named
  break-glass role, every exception back into code within a day or two. Order of work (exercise): accounts and
  sign-in by hand and written down, state bucket, budget alert, network, DNS (`prevent_destroy`), container
  platform, database last.
- **Ch. 2 (Mon 8 Feb):** first configuration, local files first, then the first real resource:
  **`stagedoor-staging-posters`** (S3, public access blocked, `default_tags`: `project=stagedoor`, `env=staging`,
  `managed_by=terraform`). Leonor approves the pull request; the plan is pasted into every pull request after.
  State still on Rafaela's laptop.
- **Ch. 3 (mid-Feb):** staging subnets from one `for_each` over zones: **`10.61.0.0/24` 1a, `10.61.1.0/24` 1b,
  `10.61.2.0/24` 1c** (production from `10.60.0.0/16`, matching Handbook 4's network canon). Removing 1b from a
  `count` list renumbered the rest; the zone numbers (`1a`=0, `1b`=1, `1c`=2) are now written in `variables.tf`.
  Tiago's style-guide line: "If deleting a line from a list could renumber something that exists, the number
  needs a name." Madrid's fourth network will get `3`.
- **Ch. 4 (Tue 2 Mar):** Tiago renames a staging security group; the replacement fails (`DependencyViolation`,
  nothing removed). Fixed with `name_prefix` + `create_before_destroy`. PR template line: "For every `-/+` or `-` in
  this plan: what depends on it, and what happens to that?"
- **Ch. 5 (Wed 10 Mar):** a test managed-database password (generated by Terraform for a small staging evaluation;
  Handbook 6 owns the real RDS move) is visible in `terraform show` and the state file. Rotated; the chat message
  deleted; README rule: state is a secret and is never sent to anyone. By Thursday state is in a shared bucket.
- **Ch. 6 (Thu 11 – Mon 15 Mar):** **`stagedoor-staging-tfstate`** (versioned, encrypted), locking left as a "later".
  Mon 15 Mar 14:05 Tiago applies a DNS record, 14:06 Rafaela applies a bucket policy; the later write wins and the
  state loses the DNS record and a monitoring alarm. Recovered by importing both (no rollback); plan clean 17:20;
  `use_lockfile = true` that evening. Rules: locking before a second user; no `-lock=false` (checked in CI);
  applies from laptops to stop (Handbook 5, ch. 14). One state bucket per account, keys by layer.
- **Ch. 7 (Tue 6 Apr):** Leonor's December experiments: Route 53 zone for `stagedoor.example` and bucket
  **`stagedoor-legacy-uploads`** (the staging app reads it). Adopted with import blocks: the zone, eleven records,
  the bucket; three leftover records deleted by hand (recorded break-glass); the bucket had no public access block
  or encryption, added after checking with Sasha. `Plan: 13 to import, 2 to add, 0 to change, 0 to destroy`. Both
  with `prevent_destroy`.
- **Ch. 8 (Tue 13 Apr):** staging has 41 resources in one 900-line `main.tf`; Tiago moves them into `network`,
  `dns` and `storage` modules, plan `22 to add, 22 to destroy`; 22 `moved` blocks (`moves.tf`) give 0/0/0; applied,
  `moves.tf` removed a week later. Next month's split of the storage layer's state uses import-first, removed-second,
  an 11-minute freeze.

### Parts III–IV (ch. 9–16), written 2026-12-02

- **Ch. 9 (Tue 20 Apr 2027):** three staging services each have ~80 lines of copied ECS Terraform (one without log
  retention, one with an alarm on the wrong metric, one with a role that reads every bucket). The **`ecs-service`**
  module (Fargate service, task definition, log group with 30-day retention, an empty task role, an alarm; inputs:
  name, environment, image, cpu, memory, network); the services move onto it with `moved` blocks. By autumn it has
  23 inputs (Handbook 4's "25 near-identical definitions" pain point grows from this).
- **Ch. 10 (Tue 18 May):** nine services in two accounts call the module by local path; a log-group naming change
  would replace the log group. Modules move to their own repository **`stagedoor-terraform-modules`** with one tag
  series per module (`ecs-service/v1.4.0`); the change ships opt-in as input `log_group_prefix`; Renovate opens
  upgrade pull requests. Rules: every release has an upgrade test; no caller uses a branch.
- **Ch. 11 (second week of May):** Leonor asks about the popular public load-balancer module; Tiago reviews it.
  Decision: public module **wrapped** as Stagedoor's `alb` (six inputs, exact pin, HTTPS only, access logs);
  IAM and small modules stay their own. Rule of three: owner, exact version, wrapper if more than one team.
- **Ch. 12 (Tue 25 May):** the **load-test twin** of staging uses a workspace `loadtest`; Tiago nearly destroys
  `staging` (workspace selected that morning); `prevent_destroy` on staging's database would have stopped it.
  Fix: `environments/staging/` and `environments/prod/`, each with its own bucket and `allowed_account_ids`
  (staging `111122223333`, production `444455556666`); the twin keeps its workspace with a guard precondition.
- **Ch. 13 (Tue 1 Jun):** Inês and Javier's questions; layout `modules/`, `environments/{staging,prod}/{network,
  identity,data,services/{checkout,fans,venues,door}}`; `CODEOWNERS` (production always needs Platform);
  standard: `stagedoor-<env>-<purpose>`, `default_tags` plus `team` and `service`; `repo-check.py` (first run on
  the real repository: 14 findings). Javier's team may leave for its own repository in August.
- **Ch. 14 (Tue 8 – Mon 14 Jun):** Rafaela's week off; the one long-lived AWS key (image push, created in March by
  Sasha's team) and the apply role on her laptop. Pipeline: plan on pull request (read-only role), plan again after
  merge, protected-environment approval, apply the saved plan, confirming plan; OIDC roles
  `stagedoor-staging-terraform-plan` and `-apply`; production approval by Platform plus the owning team; summariser
  blocks deletion of protected types. Long-lived keys in the account: zero.
- **Ch. 15 (Tue 15 Jun):** Javier's team gives a Madrid-facing test environment staging's `10.61.0.0/16`;
  Tiago spots it in review. `network` module validation rejects reserved ranges (`10.40.0.0/24` Atlantica's
  private network, `10.60.0.0/16`, `10.61.0.0/16`); Madrid gets **`10.62.0.0/16`**; `terraform test` per module.
- **Ch. 16 (Tue 22 Jun):** a staging bastion's security group had port 22 open to `0.0.0.0/0` from Wed 16 to
  Tue 22 Jun (about 3,000 failed logins, none successful), approved in a 300-line plan. Conftest rules (open
  ports, tags, protected deletes with expiring exceptions, no access keys, reserved ranges); warn for two weeks
  (11 findings), then enforce open ports; a service control policy asked of Leonor (Chapter 18 returns to it).

### Parts V–VI (ch. 17–25), written 2026-12-02

- **Ch. 17 (Tue 6 Jul 2027):** production network built from the `network` module, `10.60.0.0/16`: tiers app
  (netnum 0–2), public (100–102), data (200–202), so staging is `10.61.0.0/24`… app, `10.61.100.0/24`… public,
  `10.61.200.0/24`… data; production **NAT per zone** (`nat_mode = "per_zone"`), staging one; S3 gateway endpoint;
  NAT EIPs `198.51.100.11`–`.13` (the payment provider allow-lists them) with `prevent_destroy`; `Plan: 38 to add`.
- **Ch. 18 (Tue 13 Jul):** the pipeline's apply role was `AdministratorAccess`; split per layer, a permissions
  boundary for roles it creates, per-service policies beside the services; Identity Center: `ReadOnly`, `Developer`
  (staging only), `Administrator` (Platform, four-hour sessions, break-glass); region-lock SCP (after a week on a
  sandbox unit).
- **Ch. 19 (Tue 7 Sep):** a provider bump plans to replace `module.data.aws_db_instance.tickets` (the story's
  attribute: `db_name`, read differently); fixed by setting `db_name = "tickets"`; the apply role gets an explicit
  deny on `rds:DeleteDBInstance`, `rds:DeleteDBCluster` and `kms:ScheduleKeyDeletion`, deletes only via break-glass.
- **Ch. 20 (Thu 16 Sep):** a venue chain's security questionnaire (Q31: who can read the production database
  password?): eleven people through the state bucket. Fixed: RDS `manage_master_user_password`, services read by
  reference, state bucket moved to a KMS key limited to the pipeline roles, nightly state scan (first night finds an
  old staging access key and a Redis password). The venue chain signs in October.
- **Ch. 21 (Fri 15 – Mon 18 Oct):** during an on-sale the on-call engineer opens port 8443 to `0.0.0.0/0` with
  break-glass; the nightly drift job reports Saturday 03:00, read Monday. Adopted properly: 8443 from the provider's
  range `203.0.113.64/28`. The drift job now posts to the layer owner's channel; break-glass announces itself.
- **Ch. 22 (Tue 26 Oct):** AWS provider 5 → 6 by layer, eleven deprecation warnings cleared first; a clean
  `tofu plan` on a copy of staging; decision: stay on Terraform (ephemeral values, vendor support), re-test every six
  months, never both tools on one state.
- **Ch. 23 (Tue 2 Nov):** Spain: `environments/es`, `country` module, **`10.63.0.0/16`** (the Madrid test
  environment of June has `10.62.0.0/16`); `49 to add`; live **Tue 16 Nov 2027**; time from request to environment
  eleven working days (Madrid test) → under half a day.
- **Ch. 24 (Tue 9 Nov):** production's one state (250 resources) takes 11 minutes to plan; a stuck service blocks
  everything; one `-target` apply (checkout) with conditions; then split into five states (network, identity, data,
  one per team's services) plus `es`; values shared through SSM parameters.
- **Ch. 25 (Mon 22 Nov – Fri 10 Dec):** readiness review: estate page (Friday 3 Dec), change (checkout minimum
  tasks 6 → 12, staging Thu 25 Nov, production Thu 2 Dec), drift review (a cost-tool tag excluded, an unmanaged test
  bucket deleted), recovery drill (Mon 6 Dec, 22 minutes), change freeze Mon 6 – Mon 13 Dec enforced by the apply
  job; the on-sale on **Fri 10 Dec 2027** (Handbook 4, chapter 1): the infrastructure held; the six slow minutes
  were scaling, which Handbook 4 tells.

## 7. Handbook 7 · Running PostgreSQL in Production (2026–2028)

Outline and plan: `docs/HANDOFF-handbook-7-postgres.md`. Facts below are canon once a chapter is written. Already canon from other
books: see section 3 of that handoff. Lab scripts: `docs/postgres-lab/`. Dates are checked against a calendar.

### Parts I–II (ch. 1–8), written 2026-12-03

- **Ch. 1 (Thu 12 Mar 2026):** Sasha starts Tiago's database education on a whiteboard; `door-1` runs PostgreSQL 13 (community support ended
  Nov 2025). Tiago runs a scratch cluster on his laptop on port 5433. The seat-holds table is bigger than it should be: vacuum behind since a
  long report the month before. Wiki line: *a row is a list of versions; if a table is big and shrinks nothing, ask who is holding the garbage.*
- **Ch. 2 (Fri 24 Apr 2026, 10:00 on-sale; found Sat 9 May):** Quinta Dourada at Teatro Aliança, Coimbra (fictional): 411 tickets in nine
  minutes. At the door on 9 May two fans hold row C, seat 14; the two orders are 31 ms apart (check-then-insert in the app, no constraint). Mon 11 May:
  nine double-sold seats found, one buyer per seat refunded, then three changes: a partial unique index (one live ticket per seat per event) with
  insert-first and a "seat just taken" message; seat holds with `FOR UPDATE SKIP LOCKED`; a retry loop for serialization failures and deadlocks only
  (three tries, 0–50 ms random delay). Sasha rejects `SERIALIZABLE` everywhere: *a constraint is a rule the database enforces.*
- **Ch. 3 (Wed 17 Feb 2027, Spain launch weeks away):** Tiago (venue tools team) sees opening night at Sala Cobre, Madrid (fictional) shown as
  doors 20:00 instead of 21:00: `starts_at` was a `timestamp` and the Lisbon-time app read it as Lisbon time. The 2023 venues table also allowed
  capacity 0 and a CSV import left `country = 'Portugal'`. Fri 19 Feb: one migration (timestamptz, `venues.timezone`, two CHECKs). Wiki: *if it's a
  rule of the business, it belongs in the schema, with a name.* Ch. 17 tells how the type change was done online.
- **Ch. 4 (Mon 8 Mar 2027, two weeks; whiteboard review Fri 19 Mar):** schema version 2 (venues, seats, events, fans, orders, tickets, seat_holds;
  `docs/postgres-lab/schema.sql`). Two known gaps written down: a ticket or hold can name a seat from a different venue than its event.
- **Ch. 5 (Tue 4 May 2027):** Diogo Ramos (Fans lead) reports the "My tickets" page collapsing during on-sales. The query takes 160 ms on staging,
  reads 19,050 pages for four rows; Sasha: 300 page loads a second means 48 cores. Team habit: a pull request that touches a query shows its plan.
- **Ch. 6 (Thu 6 May 2027):** the two indexes (0.08 ms, 26 pages). Measured write cost: 100,000 inserts about 17 times slower with five indexes than
  with none (50 ms against 850). Staging had one unread index and one duplicate. Rule: every new index goes in with the plan that needs it; every
  quarter someone reads `pg_stat_user_indexes`.
- **Ch. 7 (Tue 18 May 2027):** Inês Carvalho (just joined, Venues lead): the venue dashboard takes four seconds; the ORM issues 25 queries. Tiago's
  one-join version was 23 times slower (53.6 ms against 2.3 ms) because `door-4` still has `random_page_cost = 4.0`; at 1.1 the join takes 2.4 ms.
  Sasha changes it cluster-wide in the next maintenance window; Tiago's join ships because the app will be on RDS (round trips cost more there).
  Rule: *sort by total time; prove the fix with the same numbers.*
- **Ch. 8 (Wed 9 Jun 2027; fixes Fri 11 Jun):** venue orders list moves from OFFSET to keyset on `(created_at, id)`; the dashboard header ("12,408,331
  tickets sold") reads the planner's estimate hourly; the settlement report becomes materialized view `daily_sales`, refreshed concurrently at 04:00
  Lisbon time from a role with a 5-minute timeout and 64 MB `work_mem`. Reports still run on the primary: a gap closed in ch. 15.

### Parts III–IV (ch. 9–16), written 2026-12-03

All on `door-4` (self-managed PostgreSQL 16, 16 cores); the RDS move is still ahead (Handbooks 5 and 6 own it).

- **Ch. 9 (Tue 29 Jun 2027, 14:10):** a migration (`ALTER TABLE`) waits behind a long report and checkout queues behind the migration. Rules: `lock_timeout` on every migration, no long transactions on the primary, watch the lock queue.
- **Ch. 10 (Fri 9 Jul 2027):** bloat on the seat-holds table; open snapshots hold back vacuum; HOT updates and fillfactor 70 (376,257 HOT updates against 324).
- **Ch. 11 (Fri 16 Jul 2027, 10:00 on-sale):** `FATAL: sorry, too many clients already` with 8 app servers x 40 connections against `max_connections = 200`, CPU at 35%. Fix by Sasha: PgBouncer, transaction mode, pool 40, app pools cut to 8; the 6 Aug on-sale peaks at 310 waiting clients for two seconds. Two breakages: a session advisory lock (now `pg_advisory_xact_lock`), a plain `SET` of the time zone (now a role setting).
- **Ch. 12 (Mon 2 Aug 2027):** Tiago is told to "tune Postgres"; Sasha's rule: no setting without a symptom and a before/after measurement. Seven changes (`random_page_cost = 1.1`, app-role timeouts, `work_mem` 64 MB for `reporting_ro` only, slow-query and lock-wait logging, `max_wal_size = 8GB`); two had no measurable effect and were removed.
- **Ch. 13 (Thu 12 Aug 2027, 14:07):** a support agent runs a cleanup query on production; the only backup is the 03:00 `pg_dump` (eleven hours lost). Repaired by hand in four hours by two people. Targets written down: **RPO 5 minutes, RTO 1 hour**; WAL archiving to object storage, daily base backup, nightly dump.
- **Ch. 14 (Mon 16 Aug 2027; drill Fri 20 Aug, 14:00):** Diogo drives, Tiago takes notes. First drill 74 minutes (credentials only on the production host; one night's archive gap; time zone missing from the runbook), second drill 41. (The outline's "four hours became fifteen minutes" is left to the capstone.)
- **Ch. 15 (Sat 28 Aug 2027, 21:40):** the hypervisor under `door-4` fails during a sold-out scan-in; Rafaela starts the 41-minute restore; the gate runs from the offline scan list. September: streaming replica in the second data centre, slot capped by `max_slot_wal_keep_size`, lag alarm at 30 s; reports and venue partner pages move to it (closes the chapter 8 gap). First failover test: four minutes to leave the old address (the pooler's DNS cache); next test 52 s.
- **Ch. 16 (Wed 15 Sep 2027):** a researcher reports a staging connection string with a password in a public code sample, pointing at an internet-reachable host holding last month's production data. Nothing taken as far as the logs show. Fixes: rotation, private network, masked staging data, roles `stagedoor_app` / `stagedoor_readonly` / owner role, `pg_hba.conf` with a final `reject`, TLS `verify-full`, row-level security for venue partners with `SET LOCAL`, secret manager.

### Parts V–VI (ch. 17–25), written 2026-12-04

Timeline fix agreed with Handbook 5: production RDS exists in Terraform by Sep 2027 as the *destination* (Handbook 5 ch. 19–20); `door-4` (PostgreSQL 13) stays primary until the cutover in ch. 18.

- **Ch. 17 (Tue 28 Sep 2027, three deploys to Tue 26 Oct):** door team's `scans.scanned_at` is `timestamp` (the Feb mistake again); Sasha: rehearse on a copy. Expand/migrate/contract with a trigger and batched backfill; the "instant" UTC conversion would have shifted local times by an hour. Wiki: *How we change a table*.
- **Ch. 18 (Tue 5 Oct 2027; cutover Sat 6 Nov 2027, 04:00):** one move: PostgreSQL 13 on `door-4` to PostgreSQL 16 on RDS by logical replication (pg_upgrade --link rehearsed: 11 minutes). Rehearsal found 7 tables without primary keys, one extension missing on RDS, a door-team migration that stalled replication, forgotten sequences. Writes paused 38 s; old server read-only two weeks, off 20 Nov.
- **Ch. 19 (Thu 18 Nov 2027):** two days after the Spain launch (Tue 16 Nov); Javier's nightly `DELETE` for 13-month scan retention ran three hours; rebuilt as monthly partitions, retention by dump, detach, drop.
- **Ch. 20 (Tue 8 Feb 2028; decision Tue 15 Mar 2028):** Inês proposes a payments database; Sasha: the order/payment atomicity is what is lost. Payments on their own RDS instance; outbox in ticketing, idempotency keys, reporting replica, nightly orphan check. Crash test in April.
- **Ch. 21 (Thu 11 Nov 2027; decision record Tue 16 Nov 2027):** after the cutover Joana asks why RDS; Sasha writes the decision record (RDS 16 Multi-AZ, not Aurora: write-spiky workload; exit path = nightly dump + logical replication; review Nov 2028). Aurora is one section.
- **Ch. 22 (Tue 21 Mar 2028):** the replication-lag alert (183 of 211 pages) trained everyone to ignore it; Sat 18 Mar 02:40 a slot filled the disk to 97% and was seen at 05:15. Alerts rewritten (slot WAL, lag 60 s for 10 min, disk will fill in 4 h, archiver, backup age).
- **Ch. 23 (Tue 18 Apr 2028):** capacity review for the Fri 14 Jul 2028 on-sale: measured per-purchase cost, 425 bytes and about 1.2 KB WAL; the recorded checkout mix reaches its knee at 1,900/s against a plan of 1,200/s; Sasha's margin rule (peak at half the knee) puts them one instance size up; scale up Thu 13 Jul, down Mon 17 Jul.
- **Ch. 24 (Thu 20 Jul 2028, 15:05):** the disk alert fires for real: a replica rebuild left slot `replica_2b` retaining 71 GB; dropped 15:14. Rafaela on call, Tiago shadowing (his formal on-call week is Oct 2028, Handbook 4). `max_slot_wal_keep_size` 40 GB.
- **Ch. 25 (Mon 2 Oct – Mon 16 Oct 2028):** readiness review for Maré (Fri 13 Oct, facts from Handbook 4 ch. 25); database list 31 lines, 26 green; restore drill Tue 3 Oct took 52 min (RTO 1 h); failover test Wed 4 Oct, 41 s; on the day: pooler waiting peak 140, primary CPU 58%, outbox backlog 9,000 during the provider's slow minutes, no double charges, no database page.


## 8. Handbook 8 · Observability from Scratch (Nov 2028 – 2029)

Plan: `docs/HANDOFF-handbook-8-observability.md`. Stack decided 2026-12-04 (owner accepted): **Prometheus and Grafana on EKS, CloudWatch for AWS services, OpenTelemetry everywhere; Loki and Tempo** as the logs and traces backends (ch. 12). Facts below are canon once a chapter is written.

### Where Stagedoor is in October 2028 (ch. 1, Table 1.1 and Figure 1.1)

Prometheus scrapes every service every 15 s (a request-duration histogram and a request counter per service, labels `route` and `status` only: `region` and `app_version` were dropped from the platform template in 2027 after a cardinality scare). Five Grafana dashboards, one per team, built by whoever needed one, showing average, p95 and error rate. Container stdout goes to CloudWatch Logs, **14 days** retention, formats vary by service, no common request ID. CloudWatch alarms for RDS, queues and disk; a few Prometheus alerts on error rate; alerts mostly on causes. **No tracing.** The platform template's checkout service has written one JSON line per request since Feb 2028, including `region` and `app` (from a request header).

### Part I (ch. 1–4), written 2026-12-04

- **Ch. 1 (Fri 17 Nov – Tue 21 Nov 2028):** the on-sale at 10:00 Fri 17 Nov 2028 for **Vela Norte** at **Sala Cobalto, Madrid** (fictional), sold out in 19 minutes; about 60,000 checkout requests 10:00–10:30. Support got **143** tickets (Madrid, mostly Android) from Friday evening; Joana asks Mon 20 Nov "Was something wrong on Friday?". Dashboard (green thresholds in brackets): average **464 ms** (< 1,000), p95 **874 ms** (< 2,000), errors **0.15%** (< 1%); p99 4,833 ms (not on any dashboard); 1,046 requests over 3 s. The group: **Madrid on Android app 5.3.0**, 1,234 requests (2.06%), median about 4.8 s, mean 5,385 ms, 3.08% errors; Madrid on iOS and web, and Android 5.2.4, were normal. Tue 21 Nov: Tiago answers *who* from Rafaela's CloudWatch export; *why* is unknown (no trace); the cause is **left for ch. 19**, and nothing in Part I may state it. Rafaela's wiki line: *"A dashboard is a list of questions we thought of in advance. We want to be able to ask the next one."* She will not buy a platform that month: first learn what is missing.
- **Ch. 2 (Wed 22 Nov 2028):** Rafaela's whiteboard of the three signals. The 3.9 s payments span in Figure 2.1 and the lab is a **toy**, explicitly not the cause.
- **Ch. 3 (Thu 23 Nov 2028):** Inês asks about a fan who paid and got no ticket; Tiago spends an hour matching a checkout line to a payments line (`order_id`, `orderId`, `oid`; payments logs only a provider reference); he notices an email and a card-number-like string in logs and tells Rafaela (neither pasted anywhere). Both go on her list.
- **Ch. 4 (Fri 24 Nov 2028):** Tiago adds a p99 panel (the checkout service already exports a histogram). The payment service (ECS) exports a **summary**, whose per-task p99 cannot be combined. Three platform-template rules: one agreed request-duration histogram per service; percentiles from histograms, never averaged; `region` and `app_version` return as labels with a cap on values (latest four app versions plus `other`).
- **Forward promises:** ch. 5 (semantic conventions, exponential histograms), ch. 7 (context propagation), ch. 10 (the ch. 4 lab repeated against a real Prometheus), ch. 11 (exemplars), ch. 15 (bucket boundary at each SLO threshold), ch. 19 (the cause of the Madrid slowness), ch. 20 (cardinality budgets, log and trace sampling), ch. 21 (scrubbing in the Collector), ch. 23 (shared naming conventions, 30 days of indexed request logs).

### Part II (ch. 5–9), written 2026-12-04

- **Ch. 5 (Mon 27 Nov 2028):** Rafaela's decision record after the options table (vendor agent, X-Ray SDK, Prometheus client libraries, OpenTelemetry): *"Services emit OpenTelemetry. Where the data goes is a configuration choice."* Sasha asks which option survives a change of mind.
- **Ch. 6 (Tue 28 Nov – Fri 1 Dec 2028):** Tiago instruments checkout on **staging** (FastAPI and `requests` instrumentation). His first trace has 41 spans, mostly per-message ASGI spans; Rafaela has them removed. By Fri 1 Dec the checkout trace has **eleven spans**, and shows **seven database queries** per checkout (Sasha believed three). Nothing in Part II states the cause of the Madrid slowness.
- **Ch. 7 (Wed 6 – Fri 8 Dec 2028):** two broken traces in staging: checkout calls payments through an internal client library written in 2027 on `urllib` (not instrumented), and the confirmation worker's queue messages carried no context. Fixed Thu 7 (urllib instrumentation) and Fri 8 (inject and extract in message attributes). Tiago adds a platform-dashboard panel: traces that do not start at the gateway, down to zero. Rafaela wants that number never non-zero without someone knowing.
- **Ch. 8 (Mon 11 – Wed 13 Dec 2028):** the first load test of the instrumented checkout on staging (30 pods sending straight to one default-configured Collector): the Collector pod is OOM-killed at seven minutes; four minutes of spans lost. By Wed: memory limiter, batch, three replicas behind a Service, a scrubbing list. Layout: **gateway** Deployment (agents only if a reason appears). Collector built with `ocb` (0.166.0) for the labs.
- **Ch. 9 (Mon 18 Dec 2028):** Diogo Ramos (Fans lead) agrees to add client telemetry to the apps; Tiago builds a synthetic probe (Lisbon, Madrid, Frankfurt, every minute, a test event with the payment sandbox; web flow only), which would have **passed on Friday 17 Nov**. Rafaela: *"A probe tells you the road is open. It doesn't tell you whether the people driving on it are lost."* The client-side figures are a **model** (made-up network and render times, app gives up at 10 s): for Madrid on Android 5.3.0 the server reports 96.92% success and the app 91.09%; 72 of 60,000 fans saw "try again" despite a server success; only 3.7% of the app's waiting time was outside the server (36–43% for other groups). A data-protection review (no fan ID, coarse attributes, edge-assigned region, no stored IP, kill switch) is to be held before the app ships telemetry (app releases in January 2029, not dated).
- **Forward promises:** ch. 10 (a real Prometheus run of the ch. 4 lab), ch. 15 (an app-side success objective per app version), ch. 17 (agreement between probe locations), ch. 19 (cause; ch. 9's model says the time is inside the servers), ch. 20 (tail sampling needs routing by trace ID; the app's sampling rate keeping failed purchases), ch. 21 (hardened edge Collector, scrubbing), ch. 22 (payment provider as a dependency; trace gap for third parties), ch. 23 (shared attribute list, `stagedoor.` prefix), Appendix C (the `ocb` manifest, package list, Collector build).

### Part III (ch. 10–14), written 2026-12-04

- **Ch. 10 (Mon 8 Jan 2029):** Stagedoor has run Prometheus since 2028 (a standard Helm chart on the production cluster); Tiago learns PromQL on a scratch Prometheus holding Friday 17 Nov 2028's half hour. Results (a real Prometheus on the lab data): p50 0.319 s, p95 0.907 s, p99 4.844 s; p99 by app version: android-5.3.0 9.96 s, the others 1.21–1.24 s; slice p95 11.26 s; 1.75% of requests over 3 s; error ratio 0.16%; the average of per-region p99s (wrong) 3.19 s. The slice's one-minute p99 was 11.5 s at 10:05, 18.8 s at 10:15, 11.8 s at 10:29: present the whole half hour.
- **Ch. 11 (Mon 15 Jan 2029):** the dashboard **"Checkout: how fans experience it"** (owner: Checkout team, Sasha Petrova), seven panels, in the repository as JSON; of the five existing Grafana dashboards two had not been viewed since June 2028 and were archived; a copy called "Checkout (new) (2)" is retired.
- **Ch. 12 (Mon 22 – Fri 26 Jan 2029):** logs to **Loki**, traces to **Tempo**, Grafana in front, both on object storage. Wed 24 Jan: a Fans-team developer adds a fan ID as a Loki *label* in staging; Loki refuses writes at its active-stream limit; fixed by moving the ID into the line. Wiki: *labels are for groups; identifiers go in the line.* Retention to be reviewed in ch. 20: request logs 30 days, error and warning logs 90 days, traces 7 days (sampled) or 30 days (kept error and slow), audit log archived separately.
- **Ch. 13 (Mon 29 Jan – Fri 2 Feb 2029):** Joana asks what it will cost and what happens if they leave. Decision record signed **Fri 2 Feb 2029**: application telemetry through OpenTelemetry Collectors to Prometheus, Loki and Tempo on the production EKS cluster with Grafana, for twelve months; AWS-emitted signals stay in CloudWatch (queried from Grafana); services know only OTLP; reconsider in **January 2030**, earlier if (a) over half an engineer's time on the stack over a quarter, (b) telemetry lost in an on-sale, (c) a managed offer costs less than the loaded cost of people and servers it replaces. Joana asks to see it again in **July 2029**. CloudWatch list prices read 2026-12-04 (US East): logs $0.50/GB; custom metrics $0.30 / $0.10 / $0.05 / $0.02 per metric by tier; OTel metrics $0.50/GB; Container Insights OTel metrics $0.08/GB. Stagedoor volumes in the calculator are assumptions (25 services, 20M service requests/day).
- **Ch. 14 (Wed 7 Feb 2029):** Diogo asks which namespaces use the most CPU against what they request. Label convention agreed: `namespace`, `pod`, `node`, `team` (team from a namespace label, copied by relabelling or the Collector), `service_name`. Answer: the Fans namespaces use about half of what they request; two ask for four times what they need.
- **Forward promises:** ch. 15 (bucket boundary at each SLO threshold; the app-side success objective), ch. 16 (alerts tested with `promtool test rules`), ch. 17 (Alertmanager; do not page on CPU or memory percentages; agreement between probe locations), ch. 20 (cardinality budget, retention, series growth alert), ch. 21 (hardened edge Collector, scrubbing), ch. 22 (queue age alerts, provider as a dependency, job freshness), ch. 23 (label and attribute conventions list, dashboards as code in CI with the "every query returns data" check), Appendix A (exemplar configuration, Table 8.2 metrics), Appendix B (provider table with "checked on" dates).

### Part IV (ch. 15–18), written 2026-12-04

- **Ch. 15 (Mon 12 Feb 2029):** first checkout objectives meeting (Rafaela, Sasha, Tiago, Joana). Joana asks for four nines (4.3 min a month); Tiago measured Friday 17 Nov's half hour: availability **99.85%**, **99.91% excluding Android 5.3.0** (web alone 99.89%), latency within 3 s **98.26%** (Android 5.3.0 90.4%, the others 100%). Objectives: **checkout availability 99.8%** (first draft 99.9% dropped) and **99% of requests within 3 s**, rolling 30 days; SLO document template (nine fields), review July 2029; proposed others (door scan 500 ms, confirmation email within 5 minutes, app-side success). Assumed volume for budgets: 2,000,000 checkout requests per 30 days (half hour used 5.2% of the latency budget, 2.2% of the availability budget).
- **Ch. 16 (Mon 19 Feb 2029):** Tiago writes burn-rate alerts (14.4 over 1 h and 5 min page; 6 over 6 h and 30 min page; 1 over 3 d and 6 h ticket) and five `promtool` tests (Rafaela's "how do you know they work?"); the first draft had the windows wrong. Error-budget policy signed by Sasha, Rafaela and Joana: >50% ship; 25–50% extra review, canary only, no experiments the week before an on-sale; <25% stop non-urgent changes; exhausted: freeze except fixes and security (exception needs Sasha and Joana in writing). Latency burn on Friday: 1.7 everyone, 9.7 by app version, 15.9 by region, **84 by region × app version**.
- **Ch. 17 (Mon 26 Feb – Fri 2 Mar 2029):** audit of pages 1 Nov 2028 – 31 Jan 2029: **94** pages: 60 self-resolved or duplicates, 21 could have waited, **13** urgent; rule on the wiki: *a page must be urgent, actionable now, and about a fan*; Handbook 7 ch. 22's replication-lag alert (183 of 211 pages) cited. Alertmanager: group by service, page vs ticket routes, inhibition of tickets under a page, silences with expiry, a dead man's switch, a quarterly fire drill.
- **Ch. 18 (Thu 1 Mar 2029):** first blameless review of the November incident (part 1: detection and diagnosis; the cause is still open): 71 h from start to someone who could act (Mon 20 Nov 09:05), 98 h to know who (Tue 21 Nov 12:30); support times in the lab timeline are invented. Replay: the fast burn page for Madrid / Android 5.3.0 fires in minute 1 (assumptions in the chapter). Five things needed to be seen; six actions, the sixth that support has a way and a person to raise a pattern (Joana: "why did nobody tell me on Saturday?"). **On-call rotation:** eight people from five teams, weekly Mon 10:00 (handover moved off sale mornings), primary and secondary, a shadow week, on-call pay plus time in lieu; severity levels SEV 1–3.
- **Forward promises:** ch. 19 (cause of the Madrid slowness, with the debugging method and traces; must fit: only Madrid and Android 5.3.0, median 4.8 s, 3% errors, not time-dependent, inside the servers); ch. 20 (cardinality and traffic floor; the retention review); ch. 21 (hardened edge Collector); ch. 22 (queue age, job freshness, provider as a dependency); ch. 23 (SLO documents and rules in the repository, tests in CI; dashboards CI check); ch. 24 (the on-sale and review end to end); Appendix A (promtool test syntax, Alertmanager config).

### Part V (ch. 19–22), written 2026-12-04

- **Ch. 19 (Fri 9 Mar 2029): the cause of the Madrid slowness.** The first real page on the new rules (the segment burn-rate alert, region ES-Madrid and app android-5.3.0, 10:01) on a Madrid on-sale. Cause (model, built into the lab data): the 2027 Spain launch set up **separate merchant accounts and acquirer connections by region** (`es-madrid-1`, `es-cat-1`, `pt-1`, `eu-1`); the **Android 5.3.0 app is the only client sending the new SCA v2 payload**; the **Madrid connection was still configured for 3-D Secure v1**, so the acquirer never answers a v2 request: payments waits **4 s**, retries with a v1 payload, which succeeds (~97%) or fails (~3%). The retry succeeds, so the response is a 200 and no error counted. The same cause as 17 Nov 2028 (Joana: "Is this the thing from November?"). Incident (SEV 2): 10:01 page, 10:02 ack, 10:03 roles (Rafaela leads, Tiago investigates, Diogo the app), 10:06 payments makes two acquirer calls, 10:09 grid shows only es-madrid-1 with v2 slow, 10:11 cause stated, **10:14 Diogo sets the flag forcing v1 on that connection**, 10:17 segment p95 near 1 s, alert resolves 10:23, sold out 10:21. Five contributing factors; actions: acquirer upgrade of the Madrid connection by **Fri 16 Mar 2029**, a test that sends each payload version to each connection, retry-count metric and alert. The lab's traces are a seeded model with the cause built in.
- **Ch. 20 (Mon 12 Mar 2029):** production traces had been head-sampled at 10% since February; the diagnosis worked because Rafaela's pre-sale checklist raised checkout to 100%. New rule: **tail sampling, keep every error and slow trace plus 10% of the rest** (Collector). Series budget: **50,000 per service soft, 100,000 hard** (`sample_limit`), monthly top-five review. Retention (review in July 2029): metrics raw 15 days, 5-minute remote-write copy 13 months; request logs 30 days; error/warning logs 90 days; baseline traces 7 days; kept error/slow traces 30 days; audit log separate. Lab: head sampling kept 7 of 87 slow traces, tail kept all 87 and all 32 fast error traces plus 10%: 416 of 3,000 stored.
- **Ch. 21 (Mon 19 – Wed 21 Mar 2029):** privacy review of app 5.4 telemetry with the data protection adviser: no fan identifier, region assigned at the edge, no stored IP, raw client data 30 days, an in-app switch; whether a notice or consent is required goes to the lawyers and **the release waits for the answer**. Wed 21 Mar: Tiago's scrub audit finds 3 staging spans with fans' email addresses in `exception.message` (a library printing a rejected value); the audit script goes into the Collector-change pipeline. Alerts for the pipeline itself (Watchdog, silent, absent, refusing, failing) unit-tested.
- **Ch. 22 (Mon 26 – Wed 28 Mar 2029):** 61 venues not paid on Fri 23 Mar: a configuration migration on Thu 22 Mar changed a default, the payouts job's venue list came back empty, it processed zero venues and exited 0. Rule: report last run, last success, items processed; alert on stale, absent and zero work. Also cited: the provider's slow six minutes on Maré day while its status page said operational (Handbook 4); confirmation emails backed up for forty minutes behind a stuck consumer in the winter (shallow queue, so depth alerts missed it); from now on provider calls are measured client-side with an outcome label.
- **Forward promises:** ch. 23 (shared library and conformance linter, pre-scaling gateways with the sale, SLO files in the repository, CI checks), ch. 24 (readiness review for the next big on-sale), Appendices A–C.

### Part VI (ch. 23–24), written 2026-12-04

- **Ch. 23 (Mon 2 Apr – Fri 25 May 2029):** the rollout across 25 services. Constraints: no team stops its roadmap; no change in the week before a big sale. Tiago's conformance linter on staging: **9 of 25 conform** (16 with one to three problems each: missing version, missing environment, missing team, camel-case attributes, personal-looking attribute names, identifiers in span names, custom attributes without the `stagedoor.` prefix). The 25 services (invented names): checkout, waiting-room, ticketing, seat-holds, orders, pricing, payments (Checkout); fans-api, accounts, notifications, search, recommendations, fan-web (Fans); posters, venue-tools, payouts, reports, venue-onboarding, exports (Venues); scan-api, door-sync, door-devices (Door); gateway, flags, audit-log (Platform). Conventions v1 (April 2029) on one page; shared library (one start-up call); four waves: 1 Checkout's seven (2–13 Apr), 2 Fans' six (16–27 Apr), 3 Venues' six and Door's three (30 Apr – 11 May), 4 Platform's three and clean-up (14–25 May). "Done" is a seven-point list. App 5.4.0 shipped after the privacy answer (Tue 24 Apr 2029, in the story).
- **Ch. 24 (Fri 22 Jun 2029): the capstone sale.** A summer residency at Sala Cobalto, Madrid, ~120,000 fans expected, 900 fans/s admission. Readiness review run Mon 18 Jun (nine automatic checks, six manual attestations). The payment provider is slow 10:06–10:13 (every call 2–5 s), `ProviderSlow` pages at 10:10 (four minutes, from the ch. 22 test), Tiago rules out a slice by 10:12, admission 900→700/s at 10:13 (runbook, Handbook 4), provider recovers 10:13, page clears 10:19, sold out 10:22; checkout p95 ≤ 3.5 s, errors peak 0.06%; one dead-letter message → ticket. Review Mon 25 Jun, three small actions. Figures other than the four-minute detection are illustrative.
- **Open for owner review:** Handbook 9 (CI/CD) is next in the series; the Postgres book's chapter 25 date for Maré (Fri 13 Oct 2028) and the 10:07–10:13 provider slowdown are cited here and must not be changed.
