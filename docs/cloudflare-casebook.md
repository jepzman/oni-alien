# Spokeful casebook (Handbook 6 · Cloudflare for Cloud Engineers)

A **standalone** story, created 2026-12-03 for Handbook 6. It shares nothing with Larder, Stagedoor, MetroVolt or any other
story in this repository: no people, no companies, no dates. Every fact a chapter adds goes here, with its chapter. Dates are
checked against a calendar. Domains use the reserved `.example` TLD; public IPs use documentation ranges
(`203.0.113.0/24`, `198.51.100.0/24`).

## 1. The company

**Spokeful** is an online marketplace for refurbished bicycles, based in **Utrecht**, founded 2022. Sellers (small workshops
and individuals) list bikes with 8–20 photos each; buyers browse, message and pay on the site. About 60,000 live listings in
the autumn of 2026. Buyers are mostly in the Netherlands, Germany and Belgium, with a growing share in the UK, Poland and
Spain, and a small, noisy minority far outside Europe (Singapore, Brisbane) who keep clicking "ship to me".

Site `www.spokeful.example`, API `api.spokeful.example`, images `img.spokeful.example`, staff tools `admin.spokeful.example`.

**Technology at the start (Jan 2027):** a Python (Django) monolith on **AWS ECS Fargate** behind an Application Load Balancer in
**eu-central-1 (Frankfurt)**; **RDS for PostgreSQL**; photos in **S3** served straight from the bucket and through
**CloudFront for a single path** that nobody trusts; DNS in **Route 53**; a WAF on the ALB with three rules written in a hurry.
Origin load balancer address (documentation range): `203.0.113.40`. The admin tools are reachable only through a VPN that
nobody likes.

**Flash sales:** twice a year Spokeful runs a "Bike Week" sale: 24 hours, one thousand bikes at a fixed price, starting at a
published minute. Traffic is calm for weeks, then ten times normal in the first five minutes.

## 2. People (pronouns are canon; never infer them)

| Who | Pronouns | Role |
| --- | --- | --- |
| **Sam Okafor** | they/them | co-founder and CTO; wrote the first version in 2022 |
| **Noor Haddad** | she/her | first platform engineer, joined **Mon 7 Sep 2026**; patient, writes things down |
| **Bas de Wit** | he/him | backend developer since 2023; owns the listings and search code; the developer-track lead |
| **Mei Lin Tan** | she/her | solution architect, joined Nov 2026 from a retail bank; the architect-track lead |
| **Ravi Nair** | he/him | support lead; the first to notice when customers are affected |

## 3. Arc and episodes

Dates are proposals until a chapter writes them; the weekday has been checked with Python.

| When | What | Chapter |
| --- | --- | --- |
| Tue 5 Jan 2027 | After a weekend of scraped listings, Mei asks what exactly a "CDN with a WAF" would change; Noor draws the map | 1 |
| Wed 13 Jan 2027 | Bas, in Utrecht, and a buyer in Singapore load the same listing; the numbers, and `colo` | 2 |
| Mon 18 Jan 2027 | Noor creates the account in the company's name (not her own address) and a scoped token for Terraform | 3 |
| Tue 26 Jan 2027 | DNS moves; the photo path is fast, the listing page is not cached, and a sold bike's page stays up for two hours | 4 |
| Thu 4 Feb 2027 | A 526 after turning on Full (strict); the origin certificate; rate limit on the login; Turnstile on sign-up | 5 |

## 4. Facts added by each chapter

(Chapters add to this table as they are written.)

| Ch. | Facts |
| --- | --- |
| 1 | Sam's whiteboard map of the four families; target date "Feb 1" for the first move. |
| 2 | Singapore buyer: 168 ms round trip, 70 ms page build, 574 ms to first page. Ravi's support ticket. Rule agreed: "photos first". |
| 3 | Account under cloud-admin@spokeful.example; Noor and Sam are Super Administrators; Bas and Mei Lin members; two-factor on; one token, terraform-spokeful-config, with scope and expiry in the runbook. Domain added, pending, all records DNS-only. |
| 4 | Proxy turned on for img (Tue 26 Jan 2027); photos HIT. Listing pages cached by rule, sold bike stayed up two hours (Free Edge TTL floor is 2 h). Fix: purge by URL on sale, Cache-Tag on listing pages, rule excludes session cookie, /account, /basket. Open question for the capstone: what if the purge call fails. |
| 5 | 526 on Thu 4 Feb 2027 (private ACM certificate). Fixed with an Origin CA certificate imported into ACM. Rule: Full (strict) always. Always Use HTTPS, HSTS at one day. Free rate limit spent on /login (Managed Challenge); Turnstile on sign-up with server-side check. Open question: will it survive Bike Week. |
| 6 | Tue 9 Feb 2027: Bas's first Worker (health and availability), on workers.dev; route `www.spokeful.example/api/availability/*`, Django keeps the rest. Bike Week spring sale is **Mon 22 March 2027**. |
| 7 | Thu 11 Feb 2027: the Worker sorting 5 MB of search hit error 1102 on Free; sorting went back to the database; Spokeful moved to Workers Paid. |
| 8 | Mon 15 Feb 2027: Turnstile secret found in `vars` in a PR; revoked, stored as a secret; `.dev.vars` ignored; `wrangler types` added to CI. |
| 9 | Thu 18 Feb 2027: ~1M photos move from S3 to R2 with Sippy; `new-checkout` flag in KV showed two baskets for a minute; flag now read once per visit and kept in a cookie. |
| 10 | Tue 23 Feb 2027: truth stays in Postgres on RDS; D1 holds a bike-status read model updated by Django; Hyperdrive via tunnel for a few listing queries; checkout always asks Postgres. |
| 11 | Thu 25 Feb 2027: one Durable Object per bike (sale) reserves stock; no double sale. Open: payment failing after a reservation. |
| 12 | Tue 2 Mar 2027: order is a four-step Workflow (reserve, charge, mark sold, receipt) with compensation and a 10-minute unpaid expiry; emails on a queue with a dead-letter queue; nightly sweep is a cron that starts a Workflow. |
| 13 | Thu 4 Mar 2027: Bike Week landing page rebuilt as static assets plus one cached API route in the Worker. |
| 14 | Tue 9 Mar 2027: "ask about this bike" via retrieval; AI Gateway with a daily limit and cache; prompt logging off until Sam and Mei Lin decide; the assistant never states price or availability. |
| 15 | Thu 11 Mar 2027: invoice renderer becomes a Container controlled by a Durable Object; idle timeout number recorded for review; Django stays on Fargate. |
