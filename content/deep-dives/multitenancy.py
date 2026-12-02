# Deep dive 16 · Multitenancy. Builds on Vol. 3 note 7 (multitenancy) and Vol. 5 note 3 (least privilege).
# Example: Ledgerly, an invoicing SaaS. Acme is a small tenant (40 seats); Birch is an enterprise (9,000 seats).
# Every SQL result printed in the dive was produced on a real PostgreSQL 16.15 scratch cluster (see the lab).
# Helpers (mn, full, tbl, drill, code, fig, checklist) are injected by scripts/build_notes.py from scripts/dive.py.

# ------------------------------------------------------------------ 1 recap
models_svg = '''
  <rect class="bx" x="10" y="20" width="220" height="150" rx="8"/><text class="lbl" x="120" y="46" text-anchor="middle">shared tables</text>
  <rect class="bx-y" x="30" y="62" width="180" height="24" rx="4"/><text class="soft" x="120" y="79" text-anchor="middle">t1 · t2 · t1 · t2 …</text>
  <rect class="bx-y" x="30" y="92" width="180" height="24" rx="4"/><text class="soft" x="120" y="109" text-anchor="middle">t2 · t2 · t1 · t1 …</text>
  <text class="soft" x="120" y="146" text-anchor="middle">one database, one set of tables</text>
  <rect class="bx" x="270" y="20" width="220" height="150" rx="8"/><text class="lbl" x="380" y="46" text-anchor="middle">schema per tenant</text>
  <rect class="bx-g" x="290" y="62" width="85" height="60" rx="4"/><text class="soft" x="332" y="96" text-anchor="middle">acme</text>
  <rect class="bx-g" x="385" y="62" width="85" height="60" rx="4"/><text class="soft" x="427" y="96" text-anchor="middle">birch</text>
  <text class="soft" x="380" y="146" text-anchor="middle">one database, copies of the tables</text>
  <rect class="bx" x="530" y="20" width="220" height="150" rx="8"/><text class="lbl" x="640" y="46" text-anchor="middle">database per tenant</text>
  <rect class="bx-r" x="550" y="62" width="85" height="60" rx="4"/><text class="soft" x="592" y="96" text-anchor="middle">acme</text>
  <rect class="bx-r" x="645" y="62" width="85" height="60" rx="4"/><text class="soft" x="687" y="96" text-anchor="middle">birch</text>
  <text class="soft" x="640" y="146" text-anchor="middle">a whole database each</text>
  <path class="ln" d="M10 196 L750 196" marker-end="url(#a)"/><text class="soft" x="10" y="216">cheaper per tenant</text><text class="soft" x="750" y="216" text-anchor="end">stronger walls, higher cost</text>
'''
recap = '''
<p>Ledgerly sends invoices for small companies. It has 3,000 tenants. Acme has 40 seats and a few hundred invoices a month. Birch has 9,000 seats and sends four million. The data note, “the apartment block”, gave you the three data models and the lock on each door.</p>
''' + tbl(["From the note", "In one line"], [
    ["Shared tables", "one set of tables, every row tagged with <code>tenant_id</code>; cheapest"],
    ["Schema per tenant", "one database, a copy of the tables for each tenant"],
    ["Database per tenant", "the strongest isolation, the highest cost"],
    ["Row-level security", "the database adds the tenant filter to every query, so a forgotten <code>WHERE</code> cannot leak"],
]) + fig(760, 230, "Three boxes from left to right. Shared tables: one database with rows from several tenants mixed. Schema per tenant: one database with a separate schema for Acme and for Birch. Database per tenant: a separate database for each. An arrow below points right: cheaper per tenant on the left, stronger walls and higher cost on the right.",
         models_svg, "Three data models. The note ends with “start shared, move the big ones out”. This dive is about the rest of the sentence.") + mn("The data note ends with one paragraph on noisy neighbours. This dive gives them a chapter.") + '''
'''

# ------------------------------------------------------------------ 2 walls
leak_svg = '''
  <rect class="bx" x="10" y="20" width="130" height="62" rx="8"/><text class="lbl" x="75" y="48" text-anchor="middle">browser</text><text class="soft" x="75" y="68" text-anchor="middle">sends a token</text>
  <rect class="bx-g" x="170" y="20" width="130" height="62" rx="8"/><text class="lbl" x="235" y="48" text-anchor="middle">token</text><text class="soft" x="235" y="68" text-anchor="middle">tenant inside</text>
  <rect class="bx-y" x="330" y="20" width="130" height="62" rx="8"/><text class="lbl" x="395" y="48" text-anchor="middle">app code</text><text class="soft" x="395" y="68" text-anchor="middle">reads the tenant</text>
  <rect class="bx-r" x="490" y="20" width="130" height="62" rx="8"/><text class="lbl" x="555" y="48" text-anchor="middle">cache</text><text class="soft" x="555" y="68" text-anchor="middle">key needs tenant</text>
  <rect class="bx-r" x="650" y="20" width="100" height="62" rx="8"/><text class="lbl" x="700" y="48" text-anchor="middle">job queue</text><text class="soft" x="700" y="68" text-anchor="middle">carry it</text>
  <path class="ln" d="M140 51 L168 51" marker-end="url(#a)"/><path class="ln" d="M300 51 L328 51" marker-end="url(#a)"/><path class="ln" d="M460 51 L488 51" marker-end="url(#a)"/><path class="ln" d="M620 51 L648 51" marker-end="url(#a)"/>
  <rect class="bx-g" x="10" y="150" width="150" height="62" rx="8"/><text class="lbl" x="85" y="178" text-anchor="middle">database</text><text class="soft" x="85" y="198" text-anchor="middle">row-level security</text>
  <rect class="bx-r" x="190" y="150" width="140" height="62" rx="8"/><text class="lbl" x="260" y="178" text-anchor="middle">search index</text><text class="soft" x="260" y="198" text-anchor="middle">filter or index each</text>
  <rect class="bx-r" x="360" y="150" width="140" height="62" rx="8"/><text class="lbl" x="430" y="178" text-anchor="middle">file store</text><text class="soft" x="430" y="198" text-anchor="middle">prefix + signed URL</text>
  <rect class="bx-r" x="530" y="150" width="105" height="62" rx="8"/><text class="lbl" x="582" y="178" text-anchor="middle">logs</text><text class="soft" x="582" y="198" text-anchor="middle">customer data</text>
  <rect class="bx-r" x="650" y="150" width="100" height="62" rx="8"/><text class="lbl" x="700" y="178" text-anchor="middle">exports</text><text class="soft" x="700" y="198" text-anchor="middle">and emails</text>
  <path class="ln-d" d="M700 82 L700 118 L85 118 L85 148" marker-end="url(#a)"/><text class="soft" x="400" y="112" text-anchor="middle">the same tenant, carried by hand</text>
  <text class="soft" x="10" y="238">green: the wall is enforced by the machine · yellow: your code · red: needs a check each time</text>
'''
walls = '''
<p>Ask where Ledgerly's walls are, and most people point at the database. That is one wall, and it is the best one, because the database enforces it even when the code is wrong. A request touches nine other places on its way, and each needs the same tenant.</p>
''' + fig(760, 250, "A request path drawn as two rows. Top row, left to right: browser, token with the tenant inside, app code, cache, job queue. A dashed line carries the tenant from the job queue down to the bottom row: database with row-level security, search index, file store, logs, exports and emails. Only the token and database are green, meaning enforced by the machine. The cache, queue, search index, file store, logs and exports are red, meaning each needs its own check.",
         leak_svg, "One request, ten places that need to know the tenant. The database enforces it for you; the others do not.") + '''
<p>The tenant comes from one place only: the signed token, checked by the sign-in system (deep dive 07). The app reads it once, at the edge of the request, and puts it somewhere every later step can find it. It never trusts a tenant id in a URL, a body, a header or a query string. Those values come from the caller.</p>
''' + tbl(["Place", "How the tenant leaks", "What a wall looks like"], [
    ["Cache", "a key like <code>invoice:42</code> serves Acme's invoice 42 to Birch", "every key starts with <code>t:{tenant}:</code>, built in one helper that cannot be skipped"],
    ["Job queue", "a job carries an invoice id but no tenant, so the worker runs with no scope or all scope", "the tenant is part of the job envelope; the worker sets it before any query"],
    ["Search index", "one shared index, results filtered by the app after the query", "a mandatory filter added by the client library, or an index per large tenant"],
    ["File store", "a guessable path, or a signed URL that outlives the user's access", "a prefix per tenant, short-lived signed URLs, checked against the token"],
    ["Logs and traces", "invoice text and customer emails written into logs that every engineer can read", "log the ids, never the content; tag every line with the tenant so one tenant's logs can be found and deleted"],
    ["Exports and emails", "a nightly export built from a query that forgot the filter, or an email sent to the wrong tenant's list", "the same helper as everything else, and a test that sends one tenant's export to a fake inbox"],
], hot=(0, 1)) + mn("Most of these places are code you write, not the database.") + full('''<h3>The one rule behind all of them</h3>
<p>Make the tenant a <b>required input</b>, not an optional filter. A function <code>getInvoice(id)</code> has nowhere to put a tenant, so it will one day be called without one. A function <code>getInvoice(tenant, id)</code>, or a repository object that already holds the tenant, cannot be called without it. The compiler or the first test then does the reviewing.</p>
''')

# ------------------------------------------------------------------ 3 rls
rls = '''
<p>Row-level security (RLS) makes the database add the tenant filter to every query on a table, for every role it applies to. The policy is written once, next to the table. Here it is for Ledgerly's invoices, as run on a real PostgreSQL 16 cluster. The whole script is in the lab.</p>
''' + code("01-setup.sql", "the policy", '''
ALTER TABLE invoices ENABLE ROW LEVEL SECURITY;

CREATE POLICY tenant_isolation ON invoices
  USING      (tenant_id = nullif(current_setting('app.tenant_id', true), '')::bigint)
  WITH CHECK (tenant_id = nullif(current_setting('app.tenant_id', true), '')::bigint);
''') + '''
<p>The <code>USING</code> part decides which rows a query may see, change or delete. The <code>WITH CHECK</code> part decides which rows may be written. The tenant comes from a setting of the session, <code>app.tenant_id</code>, that the application sets at the start of each request. If it is not set, the comparison is against nothing, and nothing matches.</p>
''' + code("psql", "as Acme, then with no tenant", '''
BEGIN;
SET LOCAL app.tenant_id = '1';
SELECT tenant_id, id, amount_cents FROM invoices ORDER BY id;
 tenant_id | id | amount_cents
-----------+----+--------------
         1 |  1 |        12000
         1 |  2 |         8500
COMMIT;

-- a new transaction, nothing set:
SELECT count(*) AS visible FROM invoices;
 visible
---------
       0
''', plain=True) + mn("No tenant set returns zero rows, not all rows. That is the whole point: forgetting fails closed.") + '''
<h3>Setting the tenant, safely</h3>
<p>Applications reuse database connections through a pool. How the tenant is set decides whether one request can see the last request's tenant.</p>
''' + tbl(["How", "Lasts for", "Safe with a pool in transaction mode?"], [
    ["<code>SET LOCAL app.tenant_id = '1'</code>", "this transaction only", "yes: it is gone at <code>COMMIT</code> or <code>ROLLBACK</code>"],
    ["<code>SELECT set_config('app.tenant_id', $1, true)</code>", "this transaction only", "yes, and it takes a bind parameter; <code>SET LOCAL</code> does not"],
    ["<code>SET app.tenant_id = '1'</code>", "the whole connection", "<b>no</b>: the next request on that connection inherits it (drill 3)"],
], hot=(2,)) + full('''<h3>What the policy does not stop</h3>
<p>RLS applies to some roles and not others, and four doors skip it.</p>
''' + tbl(["Door", "Result", "Fix"], [
    ["the table's owner", "the owner sees every row, even with RLS on", "<code>ALTER TABLE … FORCE ROW LEVEL SECURITY</code>, and the app never connects as the owner"],
    ["a superuser or a role with <code>BYPASSRLS</code>", "always skips every policy", "never use for the application; keep for break-glass work with an audit trail"],
    ["a view owned by its creator", "runs as the owner, so it skips the policy for the caller", "<code>security_invoker = true</code> on the view (PostgreSQL 15 and later); FORCE closes it too"],
    ["a <code>SECURITY DEFINER</code> function", "runs as its owner, with the owner's rights", "avoid; if needed, set the tenant check inside it and restrict who can call it"],
]) + '''<p>The lab checks each. Of the four, “the application connects as the owner” is the one seen most often in real systems, because the same connection string was used for migrations and for the app.</p>
<h3>The cost: indexes and plans</h3>
<p>RLS adds a condition to every query, so the tenant must lead the indexes the policy can use. With Birch at 400,000 invoices and Acme at 2,000 on the same cluster, the query for amounts between 5,000 and 5,100 cents, run as Acme, plans in two ways.</p>
''' + tbl(["Index", "Plan", "Time"], [
    ["<code>(tenant_id, amount_cents)</code>", "one index-only scan, using both conditions", "0.12 ms"],
    ["<code>(amount_cents)</code> only", "two index scans combined; the amount index returns 8,080 entries from every tenant to find Acme's", "0.38 ms"],
]) + '''<p>The difference looks small on a laptop. The second plan grows with the total size of the table, the first with the size of one tenant. Put <code>tenant_id</code> first in every index and every primary key: <code>(tenant_id, id)</code>. It also makes every <code>JOIN</code> carry the tenant, and a composite foreign key <code>(tenant_id, customer_id)</code> stops a row from pointing at another tenant's parent (the last experiment in the lab).</p>''')

# ------------------------------------------------------------------ 4 drills
drills = mn("Each of these is easy to write, passes a happy-path test and is hard to see in review.") + '''
<ul class="drill-index" aria-label="The five drills">
  <li><a href="#drill-1">1 · the job with no tenant</a></li><li><a href="#drill-2">2 · the shared cache key</a></li><li><a href="#drill-3">3 · the leftover setting</a></li>
  <li><a href="#drill-4">4 · the email that exists</a></li><li><a href="#drill-5">5 · the tenant in the body</a></li>
</ul>
''' + drill(1, "The job with no tenant, and the owner login", [
    ("Timeline", "A nightly job builds a summary. It runs in a worker that has just served another request. The first transaction sets no tenant, and the policy compares against an empty setting left behind: <code>ERROR: invalid input syntax for type bigint: \"\"</code>. The job fails. At 02:00 an engineer is paged, and the quick fix is to run the job with the owner's connection string, which has no such problem."),
    ("Why", "The error came from the policy: after any <code>SET LOCAL</code>, the session keeps the setting defined but empty, so the cast fails instead of returning nothing. The policy in the chapter before uses <code>nullif(…, '')</code> for exactly this reason. And an owner connection skips the policy unless <code>FORCE</code> is on.", True),
    ("What saves you", "Write the policy with <code>nullif</code>, so an empty setting means “no rows”. Turn on <code>FORCE ROW LEVEL SECURITY</code> so even the owner is filtered. Give the job its own role, and run it once for each tenant with the tenant set, not once for everyone. A cross-tenant report goes to the warehouse."),
], "never fix an RLS error by using a role that skips RLS.") + drill(2, "The cache key with no tenant", [
    ("Timeline", "Ledgerly caches invoice pages for 60 seconds under the key <code>invoice:1</code>. Acme's invoice 1 and Birch's invoice 1 are different rows with the same number. Birch's accountant opens invoice 1 at 10:00:05, just after Acme's at 10:00:00."),
    ("Why", "Row-level security protects the database. A cache sits in front of it, and answers before the database is asked. Numbers per tenant start at 1 in most systems, so every cache key collides in the same way.", True),
    ("What saves you", "The key is built in one helper, from the tenant in the request context: <code>t:{tenant}:invoice:{id}</code>. No code builds keys by hand. A test sets two tenants to the same ids and checks that the second request does not see the first's data (chapter 9)."),
], "every key, path and queue name that holds tenant data starts with the tenant.") + drill(3, "The tenant left on the connection", [
    ("Timeline", "A new endpoint sets the tenant with <code>SET app.tenant_id = '2'</code>, without <code>LOCAL</code>, for Birch. The pooler hands that server connection to the next request, which is a health check for Acme that forgot to set a tenant."),
    ("What you see", "The lab (experiment 5) shows it: connected as the app role, after a plain <code>SET</code> to tenant 2, <code>SELECT tenant_id, id FROM invoices</code> returns Birch's invoice, with no tenant set by this request.", True),
    ("Why", "A plain <code>SET</code> lasts as long as the connection, and in transaction-pooling mode the connection outlives the request. The policy did its job for the wrong tenant.", True),
    ("What saves you", "Always <code>SET LOCAL</code> or <code>set_config(…, true)</code>, inside an explicit transaction. Make the data layer the only place that sets it. Add a pooler setting that resets session state (<code>server_reset_query</code>, or <code>DISCARD ALL</code>) and a test that runs two tenants through one connection."),
], "the tenant lives as long as the transaction, never longer.") + drill(4, "The email that already exists", [
    ("Timeline", "Birch's admin invites <code>jo@shared.example</code>. The sign-up fails with “this email is already registered”. Jo works at Acme and at Birch, as a contractor. Birch now knows that Jo has an Acme account."),
    ("What you see", "In the lab (experiment 6), a table with a global unique on email accepts the first row and refuses the second: <code>duplicate key value violates unique constraint \"users_bad_email_key\"</code>.", True),
    ("Why", "A unique constraint is global unless it includes the tenant. It tells every tenant about every other tenant, through an error message, which is a leak without a single row being read.", True),
    ("What saves you", "Unique on <code>(tenant_id, email)</code>. If one person must sign in once and belong to many tenants, keep a separate global <i>identity</i> table that stores only the sign-in, and a membership table that links it to tenants. The error message for a taken email says “check your invitations”, whether or not it exists elsewhere."),
], "a constraint or an error message can leak as well as a query.") + drill(5, "The tenant in the request body", [
    ("Timeline", "The export endpoint takes <code>{\"tenantId\": 2, \"from\": \"2026-01-01\"}</code>. It was written for the admin web app, which sends its own tenant. A customer's script sends tenant 2 with a token for tenant 1."),
    ("Why", "The caller says who it is by what it sends. The token is signed, so the system knows who the caller really is. The body is only a claim.", True),
    ("What saves you", "The tenant is read from the token and nowhere else; the body, path and query string never name it. If a tenant id does appear in a URL (<code>/tenants/2/invoices</code>), the code compares it with the token and answers 404 on a mismatch, not 403, so it does not confirm that tenant 2 exists."),
], "the tenant comes from the token, and only from the token.")

# ------------------------------------------------------------------ 5 noisy neighbour
noisy = '''
<p>The walls so far keep tenants from <i>seeing</i> each other. The second problem is that they can still <i>slow each other down</i>. Everyone shares the same CPUs, disks, connections, caches and job workers. On the 28th, Birch's finance team starts an export of four million invoices. Acme's page, which takes 80 ms on a normal day, takes 4 seconds. Acme never did anything.</p>
<p>The hard part is that every shared resource is a place where it can happen. Work through them in order of cost, cheapest first.</p>
''' + tbl(["Lever", "What it limits", "Cost", "Catch"], [
    ["<b>Per-tenant rate limits</b> at the edge", "requests per second per tenant", "low", "limits calls, not what each call does; one export is one call"],
    ["<b>Per-tenant concurrency</b> for heavy work", "how many exports, reports or imports run at once for a tenant", "low", "needs a queue that knows tenants"],
    ["<b>Fair queueing</b> in the job workers", "a big tenant's 500 jobs cannot hold all workers for an hour", "medium", "a scheduler to build or buy; round-robin by tenant"],
    ["<b>Statement timeouts</b> and connection caps by tier", "one query or one tenant holding the database", "low", "limits must be set per transaction, since the pool shares one role"],
    ["<b>Move the tenant out</b>", "gives them their own database or cell", "high", "an operations project (chapter 7); worth it only for the few"],
], hot=(0, 1)) + mn("Tenants are not equal. A limit that suits Acme is useless for Birch, so limits come from the tenant's tier, stored as data.") + '''
<h3>A worked connection budget</h3>
<p>Ledgerly's pooler holds <b>100</b> server connections to the primary. Ten are kept for migrations and admin, so <b>90</b> serve the app. Today there is no limit per tenant, and an export holds one connection for about 40 minutes.</p>
''' + tbl(["Situation", "Connections held by exports", "Share of the 90"], [
    ["20 tenants start month-end exports at once, no limit", "20", "22 %"],
    ["the same, with a global cap of 3 concurrent exports, the rest queued", "3", "3.3 %"],
    ["the cap, plus exports read from a replica", "0 on the primary", "0 %"],
], hot=(1,)) + '''<p>The cap costs the exporting tenants a few minutes of waiting. No limit costs everyone else a quarter of the database.</p>
''' + '''<p>The database's own per-role limits assume a role for each customer, and Ledgerly has one role for 3,000 tenants, so limits are set by the app, per transaction, from the tenant's tier (<code>SET LOCAL statement_timeout</code>) and counted per tenant in a gateway. Add the tenant as a label to slow queries, job metrics and latency: one graph of “time used per tenant” settles the argument about who is heavy.</p>'''

# ------------------------------------------------------------------ 6 models
silo_svg = '''
  <text class="lbl" x="130" y="22" text-anchor="middle">pool</text>
  <rect class="bx" x="20" y="34" width="220" height="130" rx="8"/><text class="soft" x="130" y="58" text-anchor="middle">one stack, 3,000 tenants</text>
  <rect class="bx-r" x="40" y="72" width="180" height="38" rx="4"/><text class="soft" x="130" y="96" text-anchor="middle">a bug can reach everyone</text>
  <text class="soft" x="130" y="186" text-anchor="middle">blast radius: 100 %</text>
  <text class="lbl" x="390" y="22" text-anchor="middle">cells</text>
  <rect class="bx" x="270" y="34" width="70" height="130" rx="8"/><text class="soft" x="305" y="60" text-anchor="middle">cell 1</text><text class="soft" x="305" y="80" text-anchor="middle">250</text>
  <rect class="bx-y" x="350" y="34" width="70" height="130" rx="8"/><text class="soft" x="385" y="60" text-anchor="middle">cell 2</text><text class="soft" x="385" y="80" text-anchor="middle">250</text>
  <rect class="bx" x="430" y="34" width="70" height="130" rx="8"/><text class="soft" x="465" y="60" text-anchor="middle">cell 3</text><text class="soft" x="465" y="80" text-anchor="middle">250</text>
  <text class="soft" x="385" y="186" text-anchor="middle">blast radius: 1 cell</text>
  <text class="lbl" x="650" y="22" text-anchor="middle">silo</text>
  <rect class="bx-g" x="540" y="34" width="70" height="130" rx="8"/><text class="soft" x="575" y="60" text-anchor="middle">Birch</text>
  <rect class="bx-g" x="620" y="34" width="70" height="130" rx="8"/><text class="soft" x="655" y="60" text-anchor="middle">Dune</text>
  <rect class="bx-g" x="700" y="34" width="50" height="130" rx="8"/><text class="soft" x="725" y="60" text-anchor="middle">…</text>
  <text class="soft" x="645" y="186" text-anchor="middle">blast radius: 1 tenant</text>
  <path class="ln" d="M20 208 L750 208" marker-end="url(#a)"/><text class="soft" x="20" y="230">cheaper to run</text><text class="soft" x="750" y="230" text-anchor="end">smaller damage, more to operate</text>
'''
cell_svg = '''
  <rect class="bx-y" x="270" y="12" width="220" height="44" rx="8"/><text class="lbl" x="380" y="40" text-anchor="middle">router + tenant directory</text>
  <rect class="bx" x="40" y="110" width="190" height="86" rx="8"/><text class="lbl" x="135" y="136" text-anchor="middle">cell A</text><text class="soft" x="135" y="158" text-anchor="middle">app · cache · database</text><text class="soft" x="135" y="178" text-anchor="middle">Acme and 2,400 more</text>
  <rect class="bx" x="285" y="110" width="190" height="86" rx="8"/><text class="lbl" x="380" y="136" text-anchor="middle">cell B</text><text class="soft" x="380" y="158" text-anchor="middle">app · cache · database</text><text class="soft" x="380" y="178" text-anchor="middle">550 more tenants</text>
  <rect class="bx-g" x="530" y="110" width="190" height="86" rx="8"/><text class="lbl" x="625" y="136" text-anchor="middle">cell C (Birch alone)</text><text class="soft" x="625" y="158" text-anchor="middle">app · cache · database</text><text class="soft" x="625" y="178" text-anchor="middle">a cell of one tenant</text>
  <path class="ln" d="M330 56 L170 108" marker-end="url(#a)"/><path class="ln" d="M380 56 L380 108" marker-end="url(#a)"/><path class="ln" d="M430 56 L590 108" marker-end="url(#a)"/>
  <text class="soft" x="380" y="228" text-anchor="middle">the directory maps tenant → cell; cells never talk to each other</text>
'''
models = '''
<p>The note names three data models. Real systems have four, because a fourth idea sits between “one stack for everyone” and “one stack for each”. Ledgerly is built here four ways, and the same five drills are run against each.</p>
''' + fig(760, 245, "Three groups. Pool: one stack holds 3,000 tenants, and a bug can reach everyone, blast radius 100 per cent. Cells: three cells of 250 tenants each, blast radius one cell. Silo: one stack each for Birch, Dune and others, blast radius one tenant. An arrow underneath points from cheaper to run on the left, to smaller damage but more to operate on the right.",
         silo_svg, "The same system built three ways. The choice is how big a mistake is allowed to be, and what each tenant costs to run.") + '''
<p>A <b>cell</b> is a complete, independent copy of the whole stack (app, cache, queue and database) that serves a fixed group of tenants. It is the idea behind “cell-based architecture”. A router in front looks up the tenant and sends the request to its cell.</p>
''' + fig(760, 250, "A box labelled router and tenant directory at the top, with three arrows to three cells below. Cell A holds Acme and 2,400 more tenants. Cell B holds 550 more tenants. Cell C holds Birch alone. A caption says the directory maps tenant to cell, and cells never talk to each other.",
         cell_svg, "Cells. A cell is as big as you decide: many tenants, or one.") + tbl(["", "Pool (shared tables)", "Bridge (schema per tenant)", "Silo (database per tenant)", "Cells (stacks of tenants)"], [
    ["Cost per tenant", "lowest", "low", "highest", "low, grows with cell count"],
    ["Wall against leaks", "RLS and code, everywhere", "schema permissions, plus code", "the database itself", "a cell boundary, plus RLS inside"],
    ["Noisy neighbour", "worst: everyone shares everything", "same CPU and disk; separate tables", "none from other tenants", "limited to the cell"],
    ["Migrations", "one migration, run once", "one per schema; thousands of runs", "one per database", "one per cell, in waves"],
    ["Ceiling", "high; limited by one database's size", "low thousands of schemas, before the catalog and <code>pg_dump</code> suffer", "cost, and the number of databases to run", "add cells without limit"],
    ["Best for", "thousands of small tenants", "hundreds of mid-sized, with a strong need for per-tenant restore", "a few regulated or huge tenants", "a large fleet where one failure must stay small"],
], hot=()) + mn("Rule of thumb, not a law: past a few thousand schemas, catalog size and dump times hurt. Measure your own database before relying on it.") + '''
<h3>Tiered products</h3>
<p>Few real products use one model. Ledgerly's plan is a <b>tier</b> per kind of tenant, stored in the directory:</p>
<ul>
  <li><b>Free and standard</b> (about 2,950 tenants): pooled, in cells of about 500 tenants.</li>
  <li><b>Business</b> (about 40 tenants): in cells with fewer tenants and higher limits.</li>
  <li><b>Enterprise</b> (Birch and about 9 others): a cell of their own, in the region they pick, with their own key (chapter 8).</li>
</ul>
<p>The code is the same in every tier; the directory says where it runs. A tenant moves up a tier by being moved, not rewritten (chapter 7).</p>
''' + full('''<h3>The migration arithmetic</h3>
<p>A change to a table in a pool runs once, in the expand–contract steps of deep dive 06. In a schema-per-tenant model it runs 3,000 times. If one migration takes 2 seconds, that is 6,000 seconds, or <b>1 hour 40 minutes</b> in a row, with a lock on each schema in turn. Eight in parallel is about 12 minutes. In every model, the migration must be written so that code at version N and N+1 both work, because tenants will be on both for a while.</p>''')

# ------------------------------------------------------------------ 7 operating
move_svg = '''
  <rect class="bx" x="7" y="40" width="138" height="60" rx="8"/><text class="lbl" x="76" y="66" text-anchor="middle">1 · copy</text><text class="soft" x="76" y="86" text-anchor="middle">still serving</text>
  <rect class="bx" x="159" y="40" width="138" height="60" rx="8"/><text class="lbl" x="228" y="66" text-anchor="middle">2 · catch up</text><text class="soft" x="228" y="86" text-anchor="middle">replay changes</text>
  <rect class="bx-r" x="311" y="40" width="138" height="60" rx="8"/><text class="lbl" x="380" y="66" text-anchor="middle">3 · pause</text><text class="soft" x="380" y="86" text-anchor="middle">writes held</text>
  <rect class="bx-y" x="463" y="40" width="138" height="60" rx="8"/><text class="lbl" x="532" y="66" text-anchor="middle">4 · switch</text><text class="soft" x="532" y="86" text-anchor="middle">directory → new</text>
  <rect class="bx-g" x="615" y="40" width="138" height="60" rx="8"/><text class="lbl" x="684" y="66" text-anchor="middle">5 · verify</text><text class="soft" x="684" y="86" text-anchor="middle">compare counts</text>
  <path class="ln" d="M145 70 L157 70" marker-end="url(#a)"/><path class="ln" d="M297 70 L309 70" marker-end="url(#a)"/><path class="ln" d="M449 70 L461 70" marker-end="url(#a)"/><path class="ln" d="M601 70 L613 70" marker-end="url(#a)"/>
  <text class="soft" x="76" y="130" text-anchor="middle">hours</text><text class="soft" x="228" y="130" text-anchor="middle">minutes</text><text class="soft bad" x="380" y="130" text-anchor="middle">seconds, visible</text><text class="soft" x="532" y="130" text-anchor="middle">instant</text><text class="soft" x="684" y="130" text-anchor="middle">delete old copy later</text>
'''
operating = '''
<p>Three thousand tenants are three thousand reasons for something to be different. Running them well comes down to four things: knowing where each tenant lives, changing the schema across all of them, moving one safely, and ending a tenant's life on purpose.</p>
<h3>The tenant directory</h3>
<p>The directory is a small table, read on almost every request and cached, and the one place that answers “where does this tenant live?”</p>
''' + tbl(["Column", "Example", "Used for"], [
    ["<code>tenant_id</code>", "<code>2</code> (Birch)", "the key"],
    ["<code>cell</code> or <code>database</code>", "<code>cell-c</code>", "routing every request"],
    ["<code>tier</code>", "<code>enterprise</code>", "limits, features and price"],
    ["<code>status</code>", "<code>active</code> · <code>moving</code> · <code>suspended</code> · <code>closing</code>", "pausing writes during a move, blocking a suspended tenant"],
]) + mn("The directory is the one thing that must be more available than any cell. Keep it small, cached and replicated.") + '''
<h3>Moving a tenant</h3>
<p>Birch has outgrown the pool, and is moving to a cell of its own. The same five steps work for moving a tenant between any two homes, and they are the sharding move of deep dive 09 at the scale of one tenant.</p>
''' + fig(760, 150, "Five boxes in a row. Step 1, copy: the tenant keeps working, takes hours. Step 2, catch up: replay changes, takes minutes. Step 3, pause: writes held for seconds, and this is the only visible gap. Step 4, switch: the directory points to the new cell, instant. Step 5, verify: compare counts and checksums, and delete the old copy days later.",
         move_svg, "Moving Birch. Only step three is visible, and it is seconds long.") + '''
<p>Between steps 3 and 4 the status is <code>moving</code>, and any write answers “try again in a moment”, which the client retries. After step 4, every router that still holds the old directory entry is told by the old cell to reload, because the old cell refuses the write (the fence from deep dive 09). Step 5 compares row counts and checksums per table, and keeps the old copy for a week before deleting it.</p>
''' + full('''<h3>Migrating the schema across tenants</h3>
<p>In a pool there is one migration. In every other model there are many, and some of them will fail. The rules that keep it safe:</p>
<ul>
  <li><b>Expand, then contract.</b> Each migration adds before it removes, so code at the old and the new version both run (deep dive 06).</li>
  <li><b>Waves.</b> An internal tenant, then 1 %, then 10 %, then the rest; a cell is the natural wave.</li>
  <li><b>A record per tenant</b> of who is done; a failed tenant is retried alone.</li>
  <li><b>Tolerate both versions</b> until the last tenant has moved, and only then contract.</li>
</ul>
<h3>Offboarding is a feature, not an afterthought</h3>
<p>A tenant leaves, and the contract says their data is deleted. The steps: <b>export</b> their data in an open format; <b>suspend</b> sign-in and keep the data through a grace period (30 days is common), with the directory status at <code>closing</code> so no job touches it; <b>delete live data</b> everywhere, including caches, search indexes, files, logs and warehouse rows; <b>let backups expire</b> and say so in the contract (“removed from backups within 35 days”); and <b>keep a certificate</b> of what was deleted and when, never the data itself.</p>
<p>Siloed tenants are simple to delete: drop the database. Pooled tenants need a delete job across every table, so <code>tenant_id</code> on every table is a business requirement too. The test: <i>delete a tenant, then look for any trace</i>.</p>''')

# ------------------------------------------------------------------ 8 keys and cost
costs = '''
<p>Large tenants ask for things small ones never do: their own key, their own region, proof that nobody else saw their data, and a price based on what they use. Each is a feature in the same place as the walls, and each needs the tenant to be a first-class idea in the system.</p>
<h3>A key per tenant</h3>
<p>Envelope encryption (Vol. 5) already uses a small key to lock each piece of data and a master key to lock the small keys. For a tenant who wants control, the master key becomes <b>theirs</b>, or at least per tenant.</p>
''' + tbl(["Option", "Who holds the key", "What it gives", "What it costs"], [
    ["one platform key", "Ledgerly", "encryption at rest, simple", "no tenant can be cut off from the data by key alone"],
    ["a key per tenant, held by Ledgerly", "Ledgerly, in a key service", "<b>crypto-shredding</b>: delete the key, and the data (even in old backups) cannot be read", "key management for thousands of keys; a cache of data keys for speed"],
    ["a key the tenant controls (“bring your own key”)", "the tenant, in their key service", "the tenant can revoke access", "a dependency on their service being up; if they delete the key, the data is gone"],
]) + mn("Crypto-shredding answers the awkward “and the backups?” question in chapter 7: if the key is gone, the backups are noise.") + '''
<h3>Metering and cost per tenant</h3>
<p>The price of a tier is a guess until the cost of a tenant is known. The cost of a pooled system is shared, so it must be <b>allocated</b>.</p>
<ul>
  <li><b>Count what the tenant does</b> (requests, rows stored, jobs, export minutes), with the tenant id on every metric.</li>
  <li><b>Split shared costs by those counts</b>, and charge a cell or a silo straight to its tenant.</li>
</ul>
''' + tbl(["Tenant", "Share of invoices", "Share of database time", "Monthly price", "Cost to serve"], [
    ["Acme (small, 40 seats)", "0.1 %", "0.05 %", "€290", "€7"],
    ["Typical standard tenant", "0.03 %", "0.02 %", "€290", "€3"],
    ["Birch (enterprise)", "21 %", "34 %", "€3,900", "€2,100 in a cell of its own"],
], hot=(2,)) + '''<p>The table is made up for this book, but the shape is real. The big tenant is a third of the load and, while pooled, a hidden loss. Once it is in its own cell, its cost is visible, and the price follows it.</p>
''' + '''<p>Limits and features for each tenant (“Birch: 20 concurrent exports, SSO, audit export”) are rows in a table of <b>entitlements</b>, not <code>if (tenant == 2)</code> in code. The same table drives the rate limits of chapter 5 and the invoice Ledgerly sends to its own customers.</p>'''

# ------------------------------------------------------------------ 9 testing
testing = '''
<p>An isolation bug does not fail loudly. Every request that works looks fine, so a test that only checks “does Acme see Acme's invoices?” passes with or without the wall. The tests that matter ask the opposite question: <b>does Acme ever see anything of Birch's?</b></p>
<h3>Five tests worth having</h3>
''' + tbl(["Test", "What it does", "Catches"], [
    ["<b>The cross-tenant canary</b>", "for every endpoint, sign in as Acme, request Birch's ids, and expect <b>404</b> (not 403, and never data)", "drills 2 and 5, and every endpoint added later"],
    ["<b>Same ids, two tenants</b>", "create invoice 1 in both tenants, read it through the cache and through search in turn", "cache and index keys with no tenant (drill 2)"],
    ["<b>No tenant, no rows</b>", "run each query path with the tenant unset and assert zero rows, and no error", "drills 1 and 3; the <code>nullif</code> case"],
    ["<b>One connection, two tenants</b>", "run request A for Birch, then request B for Acme on the same connection", "the leftover setting (drill 3)"],
    ["<b>The query linter</b>", "fail the build for a table with a <code>tenant_id</code> column, queried without a tenant predicate or outside the data layer", "new code that skips the wall"],
]) + mn("Return 404 for another tenant's id. A 403 says “it exists, but not for you”, which is a leak too.") + '''
<h3>Generate the canary from the routes</h3>
<p>Hand-writing a canary per endpoint stops being done by the tenth. Generate it: the test walks the list of routes, creates one row of each kind in two tenants, and calls every route that takes an id with the wrong tenant's token.</p>
''' + code("isolation.test.ts", "one test, every route", '''
for (const route of allRoutesWithAnId()) {
  test(`${route.method} ${route.path} hides other tenants`, async () => {
    const acme  = await signInAs("acme");
    const birch = await signInAs("birch");
    const birchId = await createFixtureFor(birch, route.resource);

    const res = await call(route, { token: acme, id: birchId });
    expect(res.status).toBe(404);              // not 200, not 403
    expect(JSON.stringify(res.body)).not.toContain("birch");
  });
}
''') + '''<p>Also break a wall on purpose in a test database (drop one policy, connect as the owner, give one job the wrong tenant) and check that something notices. Keep the dated results: when an enterprise customer asks you to prove isolation, they are the answer.</p>'''

# ------------------------------------------------------------------ 10 tools, lab, checklist
SETUP = r'''
-- run as a superuser, in a scratch database
CREATE ROLE ledgerly_owner LOGIN;          -- owns the tables; the migration tool connects as this
CREATE ROLE ledgerly_app LOGIN;            -- what the application connects as: no BYPASSRLS, owns nothing

CREATE TABLE tenants (
  id    BIGINT PRIMARY KEY,
  name  TEXT NOT NULL
);

CREATE TABLE customers (
  tenant_id BIGINT NOT NULL REFERENCES tenants(id),
  id        BIGINT NOT NULL,
  email     TEXT   NOT NULL,
  PRIMARY KEY (tenant_id, id),
  UNIQUE (tenant_id, email)                -- unique inside a tenant, not across them
);

CREATE TABLE invoices (
  tenant_id    BIGINT NOT NULL,
  id           BIGINT NOT NULL,
  customer_id  BIGINT NOT NULL,
  amount_cents BIGINT NOT NULL,
  PRIMARY KEY (tenant_id, id),
  FOREIGN KEY (tenant_id, customer_id) REFERENCES customers (tenant_id, id)
);

ALTER TABLE tenants   OWNER TO ledgerly_owner;
ALTER TABLE customers OWNER TO ledgerly_owner;
ALTER TABLE invoices  OWNER TO ledgerly_owner;
GRANT SELECT, INSERT, UPDATE, DELETE ON customers, invoices TO ledgerly_app;
GRANT SELECT ON tenants TO ledgerly_app;

-- the policy: a row is visible, and writable, only for the tenant named in the session
ALTER TABLE customers ENABLE ROW LEVEL SECURITY;
ALTER TABLE invoices  ENABLE ROW LEVEL SECURITY;

CREATE POLICY tenant_isolation ON customers
  USING      (tenant_id = nullif(current_setting('app.tenant_id', true), '')::bigint)
  WITH CHECK (tenant_id = nullif(current_setting('app.tenant_id', true), '')::bigint);
CREATE POLICY tenant_isolation ON invoices
  USING      (tenant_id = nullif(current_setting('app.tenant_id', true), '')::bigint)
  WITH CHECK (tenant_id = nullif(current_setting('app.tenant_id', true), '')::bigint);

-- seed: Acme (tenant 1) is small, Birch (tenant 2) is large
INSERT INTO tenants VALUES (1, 'Acme'), (2, 'Birch');
INSERT INTO customers VALUES (1, 1, 'ops@northwind.example'), (1, 2, 'ap@fabrikam.example'),
                             (2, 1, 'ops@northwind.example'), (2, 7, 'cfo@contoso.example');
INSERT INTO invoices VALUES (1, 1, 1, 12000), (1, 2, 2, 8500), (2, 1, 1, 990000);
'''
EXPERIMENTS = r'''
\echo '--- 1. as Acme, inside a transaction'
\c ledgerly ledgerly_app
BEGIN;
SET LOCAL app.tenant_id = '1';
SELECT tenant_id, id, amount_cents FROM invoices ORDER BY id;
COMMIT;

\echo '--- 2. no tenant set: zero rows, not all rows'
SELECT count(*) AS visible FROM invoices;

\echo '--- 3. a view run as its owner skips the policy; security_invoker restores it'
\c ledgerly postgres
CREATE VIEW big_invoices_bad AS SELECT * FROM invoices WHERE amount_cents > 1000;
ALTER VIEW big_invoices_bad OWNER TO ledgerly_owner;
GRANT SELECT ON big_invoices_bad TO ledgerly_app;
CREATE VIEW big_invoices AS SELECT * FROM invoices WHERE amount_cents > 1000;
ALTER VIEW big_invoices OWNER TO ledgerly_owner;
ALTER VIEW big_invoices SET (security_invoker = true);
GRANT SELECT ON big_invoices TO ledgerly_app;
\c ledgerly ledgerly_app
BEGIN;
SET LOCAL app.tenant_id = '1';
SELECT 'owner view' AS kind, count(*) FROM big_invoices_bad
UNION ALL SELECT 'invoker view', count(*) FROM big_invoices;
COMMIT;

\echo '--- 4. the table owner is not stopped by the policy, until you FORCE it'
\c ledgerly ledgerly_owner
SELECT count(*) AS visible_to_owner FROM invoices;
ALTER TABLE invoices FORCE ROW LEVEL SECURITY;
SELECT count(*) AS visible_to_owner_after_force FROM invoices;
\c ledgerly ledgerly_app
BEGIN;
SET LOCAL app.tenant_id = '1';
SELECT 'owner view, after force' AS kind, count(*) FROM big_invoices_bad;
COMMIT;

\echo '--- 5. plain SET on a pooled connection leaks into the next request'
SET app.tenant_id = '2';
SELECT tenant_id, id FROM invoices;

\echo '--- 6. a unique email across tenants tells Birch who Acme works with'
\c ledgerly postgres
CREATE TABLE users_bad (id serial PRIMARY KEY, tenant_id bigint, email text UNIQUE);
INSERT INTO users_bad (tenant_id, email) VALUES (1, 'jo@shared.example');
INSERT INTO users_bad (tenant_id, email) VALUES (2, 'jo@shared.example');

\echo '--- 7. a foreign key cannot point at another tenant'
INSERT INTO invoices VALUES (1, 9, 7, 100);
'''
OUTPUT = r'''
--- 1. as Acme, inside a transaction
 tenant_id | id | amount_cents
-----------+----+--------------
         1 |  1 |        12000
         1 |  2 |         8500
(2 rows)

--- 2. no tenant set: zero rows, not all rows
 visible
---------
       0
(1 row)

--- 3. a view run as its owner skips the policy; security_invoker restores it
     kind     | count
--------------+-------
 owner view   |     3
 invoker view |     2
(2 rows)

--- 4. the table owner is not stopped by the policy, until you FORCE it
 visible_to_owner
------------------
                3
(1 row)

 visible_to_owner_after_force
------------------------------
                            0
(1 row)

          kind           | count
-------------------------+-------
 owner view, after force |     2
(1 row)

--- 5. plain SET on a pooled connection leaks into the next request
 tenant_id | id
-----------+----
         2 |  1
(1 row)

--- 6. a unique email across tenants tells Birch who Acme works with
psql:02-experiments.sql:46: ERROR:  duplicate key value violates unique constraint "users_bad_email_key"
DETAIL:  Key (email)=(jo@shared.example) already exists.
--- 7. a foreign key cannot point at another tenant
psql:02-experiments.sql:49: ERROR:  insert or update on table "invoices" violates foreign key constraint "invoices_tenant_id_customer_id_fkey"
DETAIL:  Key (tenant_id, customer_id)=(1, 7) is not present in table "customers".
'''
tools = '''
<h3>Tools</h3>
''' + tbl(["Kind", "Examples", "What it does for you, and what it leaves"], [
    ["Row-level security", "PostgreSQL RLS, SQL Server security predicates, Oracle VPD", "filters at the database; leaves caches, queues, files and constraints to you"],
    ["Sharded Postgres by tenant", "Citus (distributed tables by <code>tenant_id</code>)", "puts one tenant's rows together and routes by tenant; the key decision stays yours"],
    ["Cell infrastructure", "your own routing layer, or the platform's account/project per cell", "separation of blast radius; the directory and the moves are yours to build"],
]) + mn("None of these removes the leak map of chapter 2. They each cover a row or two of it.") + '''
<h3>Lab</h3>
<p>This lab runs on a scratch PostgreSQL 16 cluster. Build Ledgerly's tables with a policy, then break the wall five ways, and watch each fix. The two scripts were run, in this order, and the output below is what they printed. First the setup, as a superuser, in an empty database:</p>
''' + code("01-setup.sql", "run as a superuser", SETUP) + '''
<p>Then the experiments. Each starts with <code>\\echo</code>, which prints its own heading. The connections change role with <code>\\c</code>, so each runs as the role named.</p>
''' + code("02-experiments.sql", "psql, role by role", EXPERIMENTS) + '''
<p>What it printed (connection messages and status lines left out):</p>
''' + code("output", "PostgreSQL 16.15", OUTPUT, plain=True) + '''
<ol class="keep">
  <li>In experiment 3, why does the owner's view count 3 and the invoker's view 2? Which tenant's row is the third?</li>
  <li>In experiment 4, what changed between the first and second count, and what should the migration tool use for that role instead?</li>
  <li>Experiment 5 returns Birch's row to a request that never named Birch. Write the two changes that make it impossible, not just unlikely.</li>
  <li>Add a table <code>payments</code> that belongs to a tenant. List everything you must do so it behaves like <code>invoices</code>.</li>
</ol>
<div class="check quiz"><h3>model answer</h3>
<details><summary>1 · Owner view and invoker view</summary><p>The view was owned by <code>ledgerly_owner</code> and ran with its rights, which skip the policy, so it also counted Birch's 990,000 invoice: three. With <code>security_invoker = true</code> it ran as the caller and saw Acme's two. After <code>FORCE</code>, even the owner's view returned two.</p></details>
<details><summary>2 · FORCE</summary><p>The owner saw all 3 invoices, then 0 once <code>FORCE ROW LEVEL SECURITY</code> was on, because no tenant was set. The migration tool connects as the owner (it must change tables); anything that must read every tenant gets a separate, audited role with <code>BYPASSRLS</code>.</p></details>
<details><summary>3 · The leftover setting</summary><p>Set the tenant only with <code>SET LOCAL</code> or <code>set_config(…, true)</code> inside a transaction, in the data layer alone; and have the pooler reset session state when it returns a connection, with the two-tenants-one-connection test of chapter 9.</p></details>
<details><summary>4 · A new tenant table</summary><p><code>tenant_id</code> first in the primary key and the indexes; <code>ENABLE</code> and <code>FORCE</code> row-level security with the policy; composite foreign keys to tenant-owned parents; <code>UNIQUE</code> as <code>(tenant_id, …)</code>; grants to the app role only; a row in the isolation tests; a delete step in offboarding.</p></details>
</div>
<h3>The review checklist</h3>
''' + checklist([
    ("The walls", ["The tenant is read from the signed token, and nowhere else", "Cache keys, queue names, search filters and file paths are built by a helper that requires the tenant", "Errors and unique constraints do not reveal other tenants"]),
    ("The database", ["Every tenant table has <code>tenant_id</code> first in its keys and indexes", "RLS is enabled and forced, with <code>USING</code>, <code>WITH CHECK</code> and <code>nullif</code>", "The app connects as a role that does not own tables and has no <code>BYPASSRLS</code>", "The tenant is set with <code>SET LOCAL</code> or <code>set_config(…, true)</code> only"]),
    ("Performance", ["Limits and concurrency caps come from the tenant's tier", "Heavy reads and exports use a replica or the warehouse", "The heaviest tenants are known by name and watched"]),
    ("Models and moves", ["The directory says where each tenant lives, is cached and replicated", "A tenant can be moved with the five steps, and one move has been rehearsed", "Migrations run in waves with a record per tenant", "The app tolerates two schema versions at once"]),
    ("Keys, cost and exit", ["Cost per tenant can be measured, and entitlements are data", "The key model per tier is chosen, with crypto-shredding where promised", "Offboarding is a written procedure with a certificate"]),
    ("Testing", ["The cross-tenant canary is generated from the routes", "Tests cover same ids in two tenants, no tenant, and one connection with two tenants", "A linter fails queries on tenant tables with no tenant"]),
])

# ------------------------------------------------------------------ the dive
DIVE = dict(
    slug="multitenancy", no=16, title="Multitenancy",
    sub="One system, many customers: where the walls really are, how a heavy tenant can still hurt the others, and how to run thousands of them.",
    summary="A deep dive on multitenancy: the data models and cells, where tenant isolation leaks beyond the database, row-level security in detail with its four bypasses, five failure drills, noisy neighbours and per-tenant limits, moving tenants, migrations and offboarding, per-tenant keys, cost and entitlements, testing isolation, and a lab run on PostgreSQL 16.",
    builds_on="Vol. 3, note 7 and Vol. 5, note 3",
    builds_on_links=[("Multitenancy", "../../data/notes/multitenancy.html"), ("Least Privilege", "../../security/notes/least-privilege.html")],
    notes=[("data", "multitenancy"), ("security", "least-privilege")],
    facts=[("Example", "Ledgerly, an invoicing SaaS with 3,000 tenants")],
    blurb="The leak map beyond the database, row-level security and its bypasses, five failure drills, noisy neighbours, pool, bridge, silo and cells, moving a tenant, isolation tests.",
    chapters=[
        dict(id="recap", nav="Recap", title="One note in sixty seconds",
             gist="Multitenancy serves many customers from one system. Three data models (shared tables, schema per tenant, database per tenant) trade cost against isolation, and row-level security puts the tenant filter in the database. This dive is about the walls the database cannot build and the performance problem the note only names.",
             body=recap),
        dict(id="walls", nav="The walls", title="Where the walls really are",
             gist="A request passes through ten places that need the tenant, and only the database can enforce it for you. The tenant comes from the signed token and nowhere else, and it is a required input everywhere, never an optional filter.",
             body=walls,
             check=[("Where does the tenant id come from, and where must it never come from?", "From the signed token. Never from the URL, body, header or query string, which the caller controls."),
                    ("Why is a cache key like invoice:42 a leak even with row-level security on?", "The cache answers before the database is asked, and invoice numbers repeat across tenants.")]),
        dict(id="rls", nav="Row-level security", title="Row-level security, for real",
             gist="A policy with USING and WITH CHECK adds the tenant filter to every query, and an unset tenant returns no rows. Set the tenant with SET LOCAL or set_config inside a transaction, never plain SET. The owner, superusers, BYPASSRLS roles, views and SECURITY DEFINER functions all skip the policy unless you close the door.",
             body=rls,
             check=[("Why does the policy use nullif(current_setting(...), '')?", "After a SET LOCAL, a session keeps the setting defined but empty, and casting an empty string to bigint raises an error instead of matching no rows."),
                    ("Name two ways the table owner or a view can skip the policy, and the fix.", "The owner skips it unless FORCE ROW LEVEL SECURITY is on; a view owned by its creator runs with the owner's rights unless it has security_invoker = true.")]),
        dict(id="drills", nav="Failure drills", title="Failure drills",
             gist="Five ways the walls get walked around: a job with no tenant fixed by using the owner login, a cache key with no tenant, a tenant left on the connection, a unique constraint that tells one tenant about another, and a tenant id taken from the request body.",
             body=drills,
             check=[("A job fails because no tenant is set. What is the wrong fix?", "Running it as a role that skips row-level security. The right fix is to run it once per tenant with the tenant set."),
                    ("Why return 404 for another tenant's id, not 403?", "A 403 confirms that the thing exists, which is itself a leak.")]),
        dict(id="noisy", nav="Noisy neighbour", title="The noisy neighbour: the hard problem",
             gist="Walls stop tenants seeing each other; they do not stop one tenant slowing the rest. Limit by tenant and tier, from rate limits and heavy-work concurrency to fair queueing, replicas, partitions and, last, moving the tenant out. A cap of three concurrent exports takes 22 % of the connections down to 3 %.",
             body=noisy,
             check=[("Why are per-role database limits no help in a shared-pool system?", "There is one role for every tenant, so limits must be set by the app per transaction, from the tenant's tier."),
                    ("Which lever is cheapest, and which is the most expensive?", "Per-tenant rate limits and concurrency caps are cheapest; moving the tenant to its own database or cell is the most expensive.")]),
        dict(id="models", nav="Models", title="Pool, bridge, silo and cells",
             gist="The models differ in cost per tenant, size of the largest mistake, migration effort and how far they scale. A cell is a complete copy of the stack serving a fixed group of tenants, so a failure stays in one cell. Real products use tiers: pooled cells for the many, a cell of one for the few.",
             body=models,
             check=[("What is the main extra cost of schema per tenant?", "Every migration runs once per schema, and the catalog and dump times grow with the schema count."),
                    ("What does a router in a cell-based system need to know?", "Which cell holds each tenant: the tenant directory.")]),
        dict(id="operating", nav="Operating", title="Running many tenants",
             gist="Keep a small directory that says where each tenant lives and what its tier and status are. Move a tenant in five steps (copy, catch up, pause, switch, verify) with seconds of visible pause. Migrate in waves with a record per tenant, and treat offboarding, backups included, as a procedure with a certificate.",
             body=operating,
             check=[("Which step of a tenant move is visible to the tenant?", "The pause, while writes are held, which is seconds long."),
                    ("Why must the app tolerate two schema versions during a rollout?", "Tenants are migrated in waves, so some are on the old version while others are on the new.")]),
        dict(id="costs", nav="Keys & cost", title="Keys, cost and limits per tenant",
             gist="A key per tenant allows crypto-shredding, which also covers backups; a key the tenant holds lets them revoke access at the price of a dependency. Metering allocates shared cost to tenants so prices follow reality. Limits and features belong in a table of entitlements, not in if-statements.",
             body=costs,
             check=[("What does deleting a tenant's key do to their backups?", "It makes them unreadable: crypto-shredding."),
                    ("Why must a feature for one enterprise tenant be data, not code?", "Otherwise every special case becomes an if-statement on a tenant id; a table of entitlements also drives limits and pricing.")]),
        dict(id="testing", nav="Testing", title="Testing isolation",
             gist="Tests must ask whether Acme ever sees Birch's data. Generate a cross-tenant canary from the route list, with the same ids in two tenants, no tenant set, and two tenants on one connection. Lint the queries, break the walls on purpose, and write the results down.",
             body=testing),
        dict(id="tools", nav="Tools & lab", title="Tools, a lab and the checklist",
             gist="Row-level security, sharding extensions, framework filters and key services each cover a row or two of the leak map. The lab builds Ledgerly's tables with a policy on a real PostgreSQL 16 cluster and breaks the wall five ways; the checklist turns the dive into review questions.",
             body=tools),
    ],
    sources="The PostgreSQL 16 documentation on row security policies (<code>CREATE POLICY</code>, <code>ALTER TABLE … FORCE ROW LEVEL SECURITY</code>) and on <code>CREATE VIEW</code>'s <code>security_invoker</code> option. Amazon Web Services, <i>SaaS Lens</i> for the Well-Architected Framework, and the SaaS Factory material on pool, bridge and silo models. Microsoft, <i>Architecture approaches for multitenant solutions</i>. Amazon Web Services, <i>Reducing the Scope of Impact with Cell-Based Architecture</i>. Martin Kleppmann, <i>Designing Data-Intensive Applications</i> (2017), for replication and partitioning background.",
)
