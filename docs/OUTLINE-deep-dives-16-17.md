# Outlines: Deep dive 16 · Multitenancy and Deep dive 17 · Kafka, the log underneath

Status **2026-12-02**: outlines approved. **Dive 16 (Multitenancy) is written and registered** (31-minute read; lab run on PostgreSQL 16.15, with experiments trimmed to five). **Dive 17 (Kafka, the Log Underneath) is written and registered** (32-minute read; lab on a real 3-node KRaft cluster, Kafka 4.1.2). Changes from the outline: chapter 10 prints the cluster scripts and the exercise answers are shorter; the Kafka lab experiments live in chapters 2–7, not only in chapter 10; the `acks=1` experiment was dropped because the high watermark made its result unclear, so drill 1 is explained, not run.
Format, chapter template, helpers and the 30-minute length rule (about 5,800–6,200 words) are in
`docs/HANDOFF-deep-dives.md`. Both dives follow it: 10 chapters, gist box per chapter, 4–6 failure-drill cards
(`Timeline → Tempting mistake → Why → What saves you → Rule`), a checkpoint of 2 questions per chapter, a lab and a
review checklist.

## Decisions needed from the owner

1. **Examples.** Deep dives keep their note's own example, not Larder (owner, 13 Nov). Proposed: Multitenancy uses an
   invoicing SaaS (**Ledgerly**: tenants Acme, a 40-seat company, and Birch, a 9,000-seat enterprise); Kafka uses
   **order 42** from the Reliable Messaging dive, so the two read as one story at a different depth. Larder's managed
   Kafka (ADR 0006) is mentioned only in a “seen at Larder” margin note.
2. **Order.** Kafka's chapter 5 and 8 lean on Reliable Messaging, and Multitenancy leans on Sharding and Indexes, all
   already written. The two are independent of each other, so either order works. Proposed: Multitenancy first (as
   asked), then Kafka.
3. **Kafka version.** Proposed: write for Apache Kafka **3.9 / 4.x** (KRaft only, no ZooKeeper), and say in one margin
   note which behaviours differ on older clusters. Managed services (MSK, Confluent Cloud, Event Hubs' Kafka endpoint)
   in the tools chapter only.
4. **Labs.** Multitenancy's lab runs for real here (PostgreSQL 16 is installed; `initdb` a scratch cluster in the
   scratchpad). Kafka's lab needs a broker: check whether a KRaft broker can be downloaded and started in this
   environment before promising outputs; if not, label the lab "written, not run" as in Handbooks 4 and 5.

---

## Deep dive 16 · Multitenancy (`multitenancy`)

**Subtitle:** One database, many customers. Where the walls really are, and what happens when one of them is thin.
**Builds on:** Data note *Multitenancy* (Vol. 3), Security *Least Privilege* (Vol. 5), *Partitioning* and
*Connection Pooling* (Vol. 3), *Sharding* (Vol. 1). **Example:** Ledgerly, tenants Acme and Birch.
**Why it qualifies:** real failure modes (leaks), several serious variants (three data models plus cells),
and a big operations story (migrations, offboarding, noisy neighbours).

| # | Chapter | Gist (what the reader leaves with) |
| --- | --- | --- |
| 1 | **The note in sixty seconds** | Recap of shared / schema / database per tenant and RLS. What this adds: the walls are more than the database, and tenants are not equal. Introduces Ledgerly. |
| 2 | **Where the walls really are** | A request's path, drawn as a figure: edge, auth, app, cache, queue, database, search index, object store, logs, email. `tenant_id` must travel through all of them. A table of the ten places leaks actually happen (cache key without tenant, background job run as "system", search index shared, signed URLs, exports, logs with customer data, unique constraints across tenants, error messages). |
| 3 | **Row-level security, for real** | The mechanism: policies, `SET LOCAL app.tenant_id` per transaction, why transaction-level pooling makes plain `SET` unsafe. What bypasses RLS: table owner (fix: `FORCE ROW LEVEL SECURITY`), superuser and `BYPASSRLS`, views run as owner, `SECURITY DEFINER` functions. Composite keys `(tenant_id, id)`, foreign keys that cannot cross tenants. Query plans with and without the tenant filter. |
| 4 | **Failure drills** | Five cards: (a) a background job with no tenant set sees nothing, so someone "fixes" it with the owner role and now sees everything; (b) a cache key without tenant serves Acme's invoice to Birch; (c) a pooled connection keeps the last tenant's setting; (d) a unique email constraint tells Birch that Acme already has a user with that address; (e) an export endpoint filters by `tenant_id` from the request body, not from the token. Each ends with a rule. |
| 5 | **The hard problem: the noisy neighbour** | Isolation of *performance*, not data. Birch runs a 4-million-row export at month end. Levers in order of cost: per-tenant rate limits and quotas, per-tenant job queues with fair scheduling, `statement_timeout` and connection limits per role, partitioning by tenant, moving the tenant out. A worked calculation of a connection budget per tenant and per tier. |
| 6 | **Models side by side** | Ledgerly built three ways (pool, bridge, silo) plus a fourth, **cells** (fixed-size stacks that each hold many tenants). Same drills run against each; decision table across isolation, cost per tenant, migration effort, tenant count ceiling (thousands of schemas strain the catalog and `pg_dump`), per-tenant restore, regional residency. Tiered products: free tenants pooled, enterprise siloed. |
| 7 | **Operating many tenants** | The tenant directory (which tenant lives where, and the routing layer that reads it). Schema migrations across 5,000 tenants: ordering, partial failure, version skew, expand–contract per tenant. Onboarding and **offboarding** (export, deletion on request, backups that still hold the data). Moving a tenant between pools, step by step with a verification query. |
| 8 | **Per-tenant keys, cost and limits** | Per-tenant encryption keys (envelope encryption) for the customers who ask, and what it costs and breaks. Metering usage to attribute cost per tenant, so a pricing tier is based on data and not a guess. Per-tenant feature flags and limits as data. Compliance asks: residency, audit logs scoped by tenant. |
| 9 | **Testing isolation** | The tests that matter: a cross-tenant "canary" test run in CI for every endpoint (log in as Acme, request Birch's ids, expect 404, not 403, to avoid confirming existence); a query linter that rejects tenant-owned tables without a tenant predicate; fault injection (unset the setting and expect zero rows, not all rows); load tests with one heavy tenant. |
| 10 | **Tools, a lab and the checklist** | What Postgres, Citus, cloud-managed offerings and frameworks (Rails/Django tenancy libraries, ORM filters) give you and leave to you. **Lab (runs here):** build Ledgerly with RLS on a scratch cluster, then break it three ways and fix each. A one-page review checklist. |

**Figures:** the leak map (ch. 2), the three models with their blast radius shaded (ch. 6), a cell diagram with the
tenant directory (ch. 6), tenant move timeline (ch. 7).
**Margin notes:** Larder (B2B accounts, Vol. 6 product notes), Vendor series (client-side tenancy in the legacy system).
**Cross-links to add on publish:** the Data multitenancy note and Security least-privilege note get a "go deeper →" link;
`PLAN-data-pipelines.md` already plans an "embedded reporting" note that should link here.
**Not covered, on purpose:** sharding mechanics (dive 09), billing systems, and SSO per tenant (dive 07 and Handbook 2).

---

## Deep dive 17 · Kafka, the log underneath (`kafka-log`)

**Subtitle:** Brokers, partitions and consumer groups, and what the settings really promise.
**Builds on:** Vol. 1 *Publish–Subscribe*, *Competing Consumers*, *Transactional Outbox*, *Idempotent Consumer*;
Data *Change Data Capture*; deep dive 02 *Reliable Messaging* (read first). **Example:** order 42 on the `orders` topic.
**Overlap rule:** Reliable Messaging already covers delivery guarantees, the outbox relay, ordering per key, dead letters,
replay and lag as concepts. This dive does not repeat them. It opens the broker and shows the mechanism and the
settings, so every claim in that dive can be traced to a configuration. Where a topic is shared, the chapter links back
and adds only the Kafka specifics.

| # | Chapter | Gist |
| --- | --- | --- |
| 1 | **Reliable Messaging in sixty seconds, and what this adds** | Recap, then the question for this dive: when I set `acks=all`, what exactly did the cluster promise? When is Kafka the wrong tool (a task queue with per-message retry, a few messages a minute)? |
| 2 | **The log on disk** | Topics, partitions, segments, the offset index. Why append-only, sequential writes and the page cache make it fast. Retention by time and size; log compaction with tombstones; tiered storage. A figure of one partition as a row of segment files with offsets. |
| 3 | **Replication, leaders and the ISR** | Leader and follower replicas, the in-sync replica set, the high watermark. `acks`, `replication.factor`, `min.insync.replicas` as one table: what you lose in each combination when a broker dies. Unclean leader election. KRaft controllers in one margin note. Links to dive 08 (replication) for the general theory. |
| 4 | **The producer, in depth** | Batching (`linger.ms`, `batch.size`), compression, retries and the duplicate they cause, the **idempotent producer** (producer id and sequence numbers) and what it does and does not cover, partitioner and key choice. A timeline of a retried send with and without idempotence. |
| 5 | **Consumer groups and rebalances** | Partition assignment, offset commits, `__consumer_offsets`. Commit before or after processing, and what each loses. Eager vs cooperative rebalancing, static membership, `max.poll.interval.ms`. Why a slow consumer leaves the group and triggers a rebalance storm. |
| 6 | **Failure drills** | Six cards: (a) a broker dies with `acks=1` and a message that was "sent" vanishes; (b) a consumer takes 6 minutes on one record, is kicked from the group and every partition is reprocessed; (c) adding partitions to a topic silently changes which partition a key goes to and breaks per-key order; (d) a compacted topic loses a delete because the tombstone expired before a slow consumer read it; (e) the disk fills on one broker because retention is by time and a producer went wild; (f) a consumer commits offsets before the database write and crashes. |
| 7 | **The hard problem: transactions and "exactly-once"** | What Kafka transactions do: atomic writes across partitions and consumer offsets (`transactional.id`, `read_committed`, zombie fencing by epoch). What they do not: effects outside Kafka. So the claim is exactly-once *within* a read–process–write loop between topics, and everything else still needs the idempotent consumer. Worked example: a stock-count stream. Cost: latency and throughput. |
| 8 | **Schemas and compatibility** | Events as a public interface across consumers you do not control. Schema registry, Avro/Protobuf/JSON Schema, compatibility modes (backward, forward, full, transitive), and which one lets you deploy consumers or producers first. Rename = new topic or new field; a table of safe and unsafe changes. |
| 9 | **Sizing, numbers and running it** | Partition count (throughput target ÷ per-partition throughput; consumer parallelism ceiling; cannot decrease), replication traffic, disk and retention arithmetic worked for order 42 at 2,000 orders a minute, cross-zone cost. Three metrics (under-replicated partitions, consumer lag in time, request latency), one dashboard, and a runbook for "lag is climbing". |
| 10 | **Beyond the basics, tools, lab and checklist** | Kafka Connect and Debezium (CDC, link to Data CDC note), Kafka Streams / Flink vs a plain consumer, MirrorMaker for multi-region, managed services and what they take off your plate. **Lab:** a single-broker KRaft cluster, produce with and without idempotence while killing the broker, and trigger a rebalance with a slow consumer (see decision 4). One-page checklist: "before this topic goes to production". |

**Figures:** a partition and its segments (ch. 2), the ISR and high watermark over time (ch. 3), a retried send with and
without sequence numbers (ch. 4), a rebalance timeline (ch. 5), transaction flow with epoch fencing (ch. 7),
compatibility matrix (ch. 8).
**Margin notes:** Larder ADR 0006 (why one managed cluster), the cross-zone Kafka traffic cost (about €700 a month) in
chapter 9.
**Not covered, on purpose:** stream-processing semantics (windows, joins, watermarks; a possible later dive), ksqlDB,
and share groups (Kafka's queue-like consumption, still new), which get one margin note in chapter 5.

---

## After the outlines are approved

For each dive, one PR: content file `content/deep-dives/<slug>.py`, entry in `DIVES`, "go deeper" links on the notes
that build on it, build, then the verify routine in `docs/HANDOFF.md` §4 (figures, 375 px, dark mode, PDF, reading time
in the 5,800–6,200 word range). Update `docs/HANDOFF-deep-dives.md` with each dive's number and status.
