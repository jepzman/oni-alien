# Deep dive 17 · Kafka, the log underneath. Builds on Vol. 1 notes 06, 07, 11, 12 and deep dive 02 (Reliable Messaging).
# Example: order 42 on the orders topic, the same order as in deep dive 02.
# Every command output in the dive comes from a real run on Apache Kafka 4.1.2: three KRaft nodes (broker and
# controller together) on one machine, Java 21, confluent-kafka 2.16 for the Python clients. See the lab chapter.
# Helpers (mn, full, tbl, drill, code, fig, checklist) are injected by scripts/build_notes.py from scripts/dive.py.

LOG_SH = r'''
kafka-topics.sh --bootstrap-server localhost:9092 --create --topic orders --partitions 3 --replication-factor 3
for i in 1 2 3; do echo "42:order 42, step $i"; done | kafka-console-producer.sh --bootstrap-server localhost:9092 --topic orders --property parse.key=true --property key.separator=:
echo "42:sent without idempotence" | kafka-console-producer.sh --bootstrap-server localhost:9092 --topic orders --property parse.key=true --property key.separator=: --producer-property enable.idempotence=false
ls -l data1/orders-[0-9]/*.log | awk '{print $5, $9}'
kafka-dump-log.sh --files data1/orders-1/00000000000000000000.log --print-data-log \
  | sed -E 's/ (lastOffset|lastSequence|producerEpoch|partitionLeaderEpoch|isTransactional|isControl|deleteHorizonMs|CreateTime|magic|compresscodec|crc|isvalid|headerKeys): [^ ]+//g; s/ (keySize|valueSize): [0-9]+//g'
'''
LOG_OUT = r'''
Created topic orders.
0 data1/orders-0/00000000000000000000.log
230 data1/orders-1/00000000000000000000.log
0 data1/orders-2/00000000000000000000.log
Dumping data1/orders-1/00000000000000000000.log
Log starting offset: 0
baseOffset: 0 count: 3 baseSequence: 0 producerId: 26 position: 0 size: 136
| offset: 0 sequence: 0 key: 42 payload: order 42, step 1
| offset: 1 sequence: 1 key: 42 payload: order 42, step 2
| offset: 2 sequence: 2 key: 42 payload: order 42, step 3
baseOffset: 3 count: 1 baseSequence: -1 producerId: -1 position: 136 size: 94
| offset: 3 sequence: -1 key: 42 payload: sent without idempotence
'''
ACKS_SH = r'''
B=localhost:9092
kafka-topics.sh --bootstrap-server $B --create --topic strict --replica-assignment 1:2:3 --config min.insync.replicas=3
kafka-topics.sh --bootstrap-server $B --create --topic safe   --replica-assignment 1:2:3 --config min.insync.replicas=2
send() { echo "$2" | kafka-console-producer.sh --bootstrap-server $B --topic $1 --producer-property acks=$3 --producer-property delivery.timeout.ms=6000 --producer-property request.timeout.ms=3000 2>&1 | grep -o "NotEnoughReplicas[A-Za-z]*" | sort -u | sed "s/^/  $1 acks=$3 $2: /"; }
read_all() { echo "  $1 holds: $(kafka-console-consumer.sh --bootstrap-server $B --topic $1 --from-beginning --timeout-ms 4000 2>/dev/null | tr '\n' ' ')"; }
send safe   a0 all
send strict a1 all
echo "== stop broker 3"
pkill -f node3.properties; sleep 12
kafka-topics.sh --bootstrap-server $B --describe --topic strict | grep Partition:
send strict a2 all
send safe   b1 all
read_all strict
read_all safe
echo "== start broker 3 again"
nohup /var/tmp/kafka/start.sh 3; sleep 15
kafka-topics.sh --bootstrap-server $B --describe --topic strict | grep Partition:
'''
ACKS_OUT = r'''
Created topic strict.
Created topic safe.
== stop broker 3
	Topic: strict	Partition: 0	Leader: 1	Replicas: 1,2,3	Isr: 1,2	Elr: 3	LastKnownElr: 
  strict acks=all a2: NotEnoughReplicasException
  strict holds: a1 
  safe holds: a0 b1 
== start broker 3 again
	Topic: strict	Partition: 0	Leader: 1	Replicas: 1,2,3	Isr: 1,2,3	Elr: 	LastKnownElr: 
'''
KEYS_SH = r'''
B=localhost:9092
put() { for k in 1 2 3 4 5 6 7 8; do echo "$k:$1"; done | kafka-console-producer.sh --bootstrap-server $B --topic keyed --property parse.key=true --property key.separator=: 2>/dev/null; }
kafka-topics.sh --bootstrap-server $B --create --topic keyed --partitions 3 --replication-factor 3
put before
kafka-topics.sh --bootstrap-server $B --alter --topic keyed --partitions 6
sleep 5
put after
kafka-console-consumer.sh --bootstrap-server $B --topic keyed --from-beginning --timeout-ms 5000 --property print.key=true --property print.partition=true 2>/dev/null \
  | awk -F'\t' '{ p=substr($1,11); if ($3=="before") b[$2]=p; else a[$2]=p }
      END { for (k=1; k<=8; k++) printf "key %d: partition %s -> %s %s\n", k, b[k], a[k], (b[k]==a[k] ? "" : "  <- moved") }'
'''
KEYS_OUT = r'''
Created topic keyed.
key 1: partition 0 -> 3   <- moved
key 2: partition 2 -> 2 
key 3: partition 2 -> 5   <- moved
key 4: partition 1 -> 1 
key 5: partition 0 -> 0 
key 6: partition 1 -> 4   <- moved
key 7: partition 0 -> 3   <- moved
key 8: partition 0 -> 3   <- moved
'''
LAG_SH = r'''
B=localhost:9092
for i in $(seq 1 90); do echo "$i:order $i"; done | kafka-console-producer.sh --bootstrap-server $B --topic orders --property parse.key=true --property key.separator=: 2>/dev/null
kafka-console-consumer.sh --bootstrap-server $B --topic orders --group billing --from-beginning --max-messages 60 >/dev/null 2>&1
kafka-consumer-groups.sh --bootstrap-server $B --describe --group billing
'''
LAG_OUT = r'''

Consumer group 'billing' has no active members.

GROUP           TOPIC           PARTITION  CURRENT-OFFSET  LOG-END-OFFSET  LAG             CONSUMER-ID     HOST            CLIENT-ID
billing         orders          0          40              40              0               -               -               -
billing         orders          1          20              35              15              -               -               -
billing         orders          2          0               19              19              -               -               -
'''
SLOW_PY = r'''
import time
from confluent_kafka import Consumer, KafkaException

t0 = time.time()
def log(msg): print(f"{time.time() - t0:5.1f}s  {msg}", flush=True)

c = Consumer({
    "bootstrap.servers": "localhost:9092", "group.id": "slow", "auto.offset.reset": "earliest",
    "enable.auto.commit": False, "max.poll.interval.ms": 6000, "session.timeout.ms": 6000,
    "heartbeat.interval.ms": 1000, "error_cb": lambda e: log(f"error: {e.name()}"),
})
c.subscribe(["jobs"], on_assign=lambda c, p: log("assigned partitions"), on_revoke=lambda c, p: log("revoked partitions"))

while time.time() - t0 < 20:
    msg = c.poll(1.0)
    if msg is None or msg.error():
        continue
    log(f"got offset {msg.offset()}: {msg.value().decode()}; working for 9 s (max.poll.interval.ms is 6 s)")
    time.sleep(9)
    try:
        c.commit(msg, asynchronous=False)
        log("committed")
    except KafkaException as e:
        log(f"commit failed: {e.args[0].name()}")
c.close()
'''
SLOW_OUT = r'''
  0.1s  assigned partitions
  0.2s  got offset 0: resize image; working for 9 s (max.poll.interval.ms is 6 s)
  9.2s  commit failed: UNKNOWN_MEMBER_ID
  9.2s  revoked partitions
  9.2s  assigned partitions
  9.2s  got offset 0: resize image; working for 9 s (max.poll.interval.ms is 6 s)
 18.2s  commit failed: UNKNOWN_MEMBER_ID
 18.2s  revoked partitions
 18.2s  assigned partitions
 18.2s  got offset 0: resize image; working for 9 s (max.poll.interval.ms is 6 s)
 27.2s  commit failed: UNKNOWN_MEMBER_ID
 27.2s  revoked partitions
'''
COMPACT_SH = r'''
B=localhost:9092
kafka-topics.sh --bootstrap-server $B --create --topic profiles --partitions 1 --replication-factor 3 \
  --config cleanup.policy=compact --config segment.ms=1000 --config min.cleanable.dirty.ratio=0.01 --config delete.retention.ms=1000
put() { kafka-console-producer.sh --bootstrap-server $B --topic profiles --property parse.key=true --property key.separator=: --property null.marker=NULL 2>/dev/null; }
printf '%s\n' u1:v1 u2:v1 u1:v2 u1:v3 u2:NULL | put
sleep 3
printf '%s\n' u3:v1 | put                    # a new record rolls the first segment, so it can be cleaned
sleep 45
kafka-console-consumer.sh --bootstrap-server $B --topic profiles --from-beginning --timeout-ms 5000 --property print.key=true --property print.offset=true --property print.value=true 2>/dev/null
'''
COMPACT_OUT = r'''
Created topic profiles.
Offset:3	u1	v3
Offset:4	u2	null
Offset:5	u3	v1
'''
TX_PY = r'''
from confluent_kafka import Consumer, Producer, KafkaException

B = "localhost:9092"

def read(isolation, group):
    c = Consumer({"bootstrap.servers": B, "group.id": group, "auto.offset.reset": "earliest", "isolation.level": isolation})
    c.subscribe(["stock"])
    seen, quiet = [], 0
    while quiet < 4:
        m = c.poll(1.0)
        if m is None or m.error():
            quiet += 1
        else:
            quiet = 0
            seen.append(m.value().decode())
    c.close()
    return seen

p = Producer({"bootstrap.servers": B, "transactional.id": "stock-writer"})
p.init_transactions()

p.begin_transaction()
p.produce("stock", key="mug", value="-2"); p.produce("stock", key="mug", value="-3")
p.flush()
print("open transaction, read_committed sees:  ", read("read_committed", "g1"))
print("open transaction, read_uncommitted sees:", read("read_uncommitted", "g2"))
p.abort_transaction()

p.begin_transaction()
p.produce("stock", key="mug", value="-1")
p.flush()
p.commit_transaction()
print("after abort and commit, read_committed sees:", read("read_committed", "g3"))

# a second producer takes over the same transactional.id; the first one is now a zombie
p2 = Producer({"bootstrap.servers": B, "transactional.id": "stock-writer"})
p2.init_transactions()
p.begin_transaction()
p.produce("stock", key="mug", value="-9")
try:
    p.flush()
    p.commit_transaction()
    print("zombie committed (should not happen)")
except KafkaException as e:
    print("zombie producer rejected:", e.args[0].name())
'''
TX_OUT = r'''
open transaction, read_committed sees:   []
open transaction, read_uncommitted sees: ['-2', '-3']
after abort and commit, read_committed sees: ['-1']
zombie producer rejected: _FENCED
'''

# ------------------------------------------------------------------ 1 recap
recap_svg = '''
  <rect class="bx" x="10" y="50" width="130" height="70" rx="8"/><text class="lbl" x="75" y="80" text-anchor="middle">producer</text><text class="soft" x="75" y="100" text-anchor="middle">order 42</text>
  <rect class="bx-y" x="210" y="20" width="330" height="130" rx="8"/><text class="lbl" x="375" y="46" text-anchor="middle">topic: orders</text>
  <rect class="bx-g" x="230" y="62" width="290" height="22" rx="4"/><text class="soft" x="375" y="78" text-anchor="middle">p0:  0 · 1 · 2 · 3 · 4 …</text>
  <rect class="bx-g" x="230" y="90" width="290" height="22" rx="4"/><text class="soft" x="375" y="106" text-anchor="middle">p1:  0 · 1 · 2 · 3 …</text>
  <rect class="bx-g" x="230" y="118" width="290" height="22" rx="4"/><text class="soft" x="375" y="134" text-anchor="middle">p2:  0 · 1 · 2 …</text>
  <rect class="bx" x="610" y="20" width="140" height="56" rx="8"/><text class="lbl" x="680" y="44" text-anchor="middle">group: billing</text><text class="soft" x="680" y="64" text-anchor="middle">reads at its own pace</text>
  <rect class="bx" x="610" y="94" width="140" height="56" rx="8"/><text class="lbl" x="680" y="118" text-anchor="middle">group: search</text><text class="soft" x="680" y="138" text-anchor="middle">its own position</text>
  <path class="ln" d="M140 85 L208 85" marker-end="url(#a)"/><path class="ln" d="M542 60 L608 48" marker-end="url(#a)"/><path class="ln" d="M542 110 L608 122" marker-end="url(#a)"/>
'''
recap = '''
<p>The deep dive on reliable messaging followed order 42 across an outbox, a broker and an idempotent consumer, and stated rules: deliver at least once, keep order per key, carry a version, watch the lag. Each rule was true for “a broker”. This dive opens the broker, and takes Kafka as the example, so that every rule can be traced to a setting, a file or a protocol message.</p>
''' + fig(760, 170, "A producer sends order 42 to a topic called orders, which has three partitions, each a numbered row of records. Two consumer groups, billing and search, read the topic independently, each at its own position.",
         recap_svg, "A topic is a set of append-only partitions. Consumer groups each keep their own position.") + tbl(["A rule from deep dive 02", "Where it lives in Kafka", "Chapter"], [
    ["“Order per key is cheap”", "the key picks the partition; one partition is one line", "2, 6"],
    ["“Exactly-once delivery does not exist”", "what acks, retries and the idempotent producer promise", "3, 4"],
    ["“Watch consumer lag”", "committed offsets against the log end", "5, 9"],
]) + mn("Read deep dive 02 first. Here we do not repeat why; we show where.") + '''
<p>Kafka is not a task queue: it does not retry one message later or delete a message once handled. It keeps a log, and each reader remembers a position. For “run this job, retry in ten minutes” use a queue; for many readers, replay and order per key, use a log.</p>
'''

# ------------------------------------------------------------------ 2 the log on disk
seg_svg = '''
  <text class="lbl" x="10" y="22">partition orders-1, on broker 1</text>
  <rect class="bx" x="10" y="40" width="200" height="60" rx="6"/><text class="lbl" x="110" y="64" text-anchor="middle">…00000.log</text><text class="soft" x="110" y="86" text-anchor="middle">offsets 0 – 99,999 · closed</text>
  <rect class="bx" x="220" y="40" width="200" height="60" rx="6"/><text class="lbl" x="320" y="64" text-anchor="middle">…100000.log</text><text class="soft" x="320" y="86" text-anchor="middle">offsets 100,000 – 199,999</text>
  <rect class="bx-y" x="430" y="40" width="200" height="60" rx="6"/><text class="lbl" x="530" y="64" text-anchor="middle">…200000.log</text><text class="soft" x="530" y="86" text-anchor="middle">active: appends go here</text>
  <path class="ln" d="M630 70 L690 70" marker-end="url(#a)"/><text class="soft" x="725" y="66" text-anchor="middle">new</text><text class="soft" x="725" y="84" text-anchor="middle">records</text>
  <rect class="bx-r" x="10" y="128" width="200" height="40" rx="6"/><text class="soft" x="110" y="153" text-anchor="middle">retention deletes files</text>
  <path class="ln-d" d="M110 128 L110 102" marker-end="url(#a)"/>
  <text class="soft" x="750" y="153" text-anchor="end">each .log has an .index: offset → byte position</text>
'''
log = '''
<p>A partition is a directory of files. Records are appended to the end of the newest file, the <b>active segment</b>, and never changed. When that file reaches a size or an age, it is closed and a new one starts. Each file is named after the offset of its first record.</p>
''' + fig(760, 190, "Three segment files in a row for one partition. The first holds offsets 0 to 99,999 and is closed. The second holds 100,000 to 199,999. The third is active, and new records are appended to it. Below, retention deletes whole closed files, and every log file has an index file that maps offsets to byte positions.",
         seg_svg, "One partition as files. Appending is sequential writing; deleting is removing a file.") + '''
<p>Here is order 42 on the real cluster. Three events are sent with the key 42, and one more from a producer with idempotence switched off. The key decides the partition (the same key always lands in the same one), so all four go to partition 1.</p>
''' + code("02-log.sh", "create, send, look at the file", LOG_SH, plain=True) + code("output", "Kafka 4.1.2, broker 1's disk", LOG_OUT, plain=True) + '''
<p>Only <code>orders-1</code> holds data; the other partitions are empty. The first batch carries three records with sequence numbers 0 to 2 and a producer id; the second shows <code>producerId: -1</code> because that producer had no idempotence (chapter 4). Records are stored in <b>batches</b>, the unit of compression, replication and checksum.</p>
''' + mn("An offset belongs to a partition. “Offset 3” means nothing without “of orders-1”.") + tbl(["What you set", "Default", "What it decides"], [
    ["<code>segment.bytes</code>, <code>segment.ms</code>", "1 GiB, 7 days", "when the active file is closed; only closed files can be deleted or compacted"],
    ["<code>retention.ms</code>, <code>retention.bytes</code>", "7 days, no limit", "when a closed file is deleted; this is also how far back a replay can go"],
]) + full('''<h3>Compaction: keep the latest value per key</h3>
<p>For a topic that describes the <i>current state</i>, such as one record per customer profile, retention by age is wrong: a customer who never changes would vanish. With <code>cleanup.policy=compact</code>, the cleaner rewrites closed segments and keeps only the newest record for each key. The lab sends five records for two users, then a record that closes the segment, and waits.</p>
''' + code("06-compact.sh", "a compacted topic", COMPACT_SH, plain=True) + code("output", "after the cleaner ran", COMPACT_OUT, plain=True) + '''<p>Offsets 0, 1 and 2 are gone, and <code>u1</code> keeps only <code>v3</code>; offsets are not renumbered, so there are gaps. <code>u2</code> ends in a <b>tombstone</b>, a record with a key and no value that means “delete this key”. It is kept for <code>delete.retention.ms</code> (24 hours by default; 1 second here), then removed by a later cleaning. The active segment is never compacted, and the cleaner runs when it decides, not when you ask.</p>''')

# ------------------------------------------------------------------ 3 replication
isr_svg = '''
  <text class="lbl" x="10" y="22">orders-1: leader on broker 1, replicas 1, 2, 3</text>
  <rect class="bx-g" x="10" y="40" width="720" height="34" rx="6"/><text class="soft" x="20" y="62">broker 1 (leader)</text>
  <rect class="bx-g" x="170" y="46" width="60" height="22" rx="4"/><rect class="bx-g" x="236" y="46" width="60" height="22" rx="4"/><rect class="bx-g" x="302" y="46" width="60" height="22" rx="4"/><rect class="bx-g" x="368" y="46" width="60" height="22" rx="4"/><rect class="bx-g" x="434" y="46" width="60" height="22" rx="4"/><rect class="bx-g" x="500" y="46" width="60" height="22" rx="4"/><rect class="bx-y" x="566" y="46" width="60" height="22" rx="4"/><text class="soft" x="200" y="62" text-anchor="middle">0</text><text class="soft" x="266" y="62" text-anchor="middle">1</text><text class="soft" x="332" y="62" text-anchor="middle">2</text><text class="soft" x="398" y="62" text-anchor="middle">3</text><text class="soft" x="464" y="62" text-anchor="middle">4</text><text class="soft" x="530" y="62" text-anchor="middle">5</text><text class="soft" x="596" y="62" text-anchor="middle">6</text>
  <rect class="bx" x="10" y="84" width="720" height="34" rx="6"/><text class="soft" x="20" y="106">broker 2 (follower)</text>
  <rect class="bx-g" x="170" y="90" width="60" height="22" rx="4"/><rect class="bx-g" x="236" y="90" width="60" height="22" rx="4"/><rect class="bx-g" x="302" y="90" width="60" height="22" rx="4"/><rect class="bx-g" x="368" y="90" width="60" height="22" rx="4"/><rect class="bx-g" x="434" y="90" width="60" height="22" rx="4"/><rect class="bx-g" x="500" y="90" width="60" height="22" rx="4"/>
  <rect class="bx-r" x="10" y="128" width="720" height="34" rx="6"/><text class="soft" x="20" y="150">broker 3 (follower, slow)</text>
  <rect class="bx-g" x="170" y="134" width="60" height="22" rx="4"/><rect class="bx-g" x="236" y="134" width="60" height="22" rx="4"/><rect class="bx-g" x="302" y="134" width="60" height="22" rx="4"/><rect class="bx-g" x="368" y="134" width="60" height="22" rx="4"/>
  <path class="ln-r" d="M563 36 L563 174"/><text class="soft bad" x="563" y="192" text-anchor="middle">high watermark</text>
  <text class="soft" x="330" y="192" text-anchor="middle">in sync: 1 and 2 (broker 3 fell behind)</text>
  <text class="soft" x="596" y="40" text-anchor="middle">uncommitted</text>
'''
replication = '''
<p>Each partition has a <b>leader</b> and <b>followers</b>. Producers and consumers talk to the leader. The followers fetch from the leader in the same way a consumer does, and append what they receive. The <b>in-sync replicas</b> (ISR) are the leader and every follower that is keeping up. The <b>high watermark</b> is the highest offset that every member of the ISR has; consumers can read only up to it.</p>
''' + fig(760, 205, "Three horizontal rows for one partition on three brokers. The leader on broker 1 holds offsets 0 to 6. Broker 2 holds 0 to 5. Broker 3, slow, holds 0 to 3 and is outside the in-sync set. A red vertical line, the high watermark, sits after offset 5, the highest offset that both in-sync replicas hold. Offset 6 is uncommitted.",
         isr_svg, "Offset 6 exists on the leader only, so no consumer can read it yet. Broker 3 has fallen out of the ISR.") + '''
<p>Three settings decide what a producer's “success” means. They are easy to confuse because each answers a different question.</p>
''' + tbl(["Setting", "Where", "The question it answers"], [
    ["<code>acks</code>", "producer", "how many replicas must have the record before I am told it worked: <code>0</code> none, <code>1</code> the leader, <code>all</code> every replica in the ISR"],
    ["<code>replication.<wbr>factor</code>", "topic", "how many copies exist"],
    ["<code>min.insync.<wbr>replicas</code>", "topic or broker", "with <code>acks=all</code>, how small may the ISR be before writes are refused"],
]) + mn("acks=all means “all of the ISR”, and the ISR can shrink to one. min.insync.replicas is the floor under it.") + '''
<h3>What you lose, combination by combination</h3>
''' + tbl(["Topic setup", "acks", "One broker down", "Two brokers down", "A leader crashes before followers copy the record"], [
    ["RF 3, min ISR 2", "all", "writes work", "writes refused", "no loss: the producer was not told success"],
    ["RF 3, min ISR 1", "all", "writes work", "writes work, on one copy", "loss possible once the ISR has shrunk to the leader alone"],
    ["RF 3, any", "1", "writes work", "writes work", "<b>the record can vanish</b>: success was reported on one copy"],
], hot=(2,)) + '''
<p>Now the cluster. Two topics on brokers 1, 2 and 3, both with the leader on broker 1: <code>safe</code> with <code>min.insync.replicas=2</code> and <code>strict</code> with 3. The script sends with <code>acks=all</code>, stops broker 3, and tries again.</p>
''' + code("03-acks.sh", "two topics, one broker stopped", ACKS_SH, plain=True) + code("output", "Kafka 4.1.2, three nodes", ACKS_OUT, plain=True) + '''
<p>With broker 3 stopped, the ISR for <code>strict</code> drops to 1 and 2. That is below its minimum of 3, so a write with <code>acks=all</code> fails with <code>NotEnoughReplicasException</code>, and the topic holds only <code>a1</code>. The <code>safe</code> topic, with a minimum of 2, still accepts <code>b1</code>. When broker 3 returns, it catches up and rejoins the ISR. The producer gets an error it can act on, rather than a success it cannot trust.</p>
''' + full('''<p>If a leader dies, the controller picks a new one from the ISR, so it has every committed record. If the ISR is empty, Kafka waits for a member to return; <code>unclean.leader.election.enable=true</code> would let an out-of-sync replica lead instead, which brings the partition back sooner and loses records. For order data, leave it off. In Kafka 4 the controller is a small Raft group (KRaft), which is why the lab stops only one of three nodes: stopping two would cost the quorum. Deep dive 08 has the theory.</p>''')

# ------------------------------------------------------------------ 4 producer
retry_svg = '''
  <text class="lbl" x="10" y="22">without idempotence</text>
  <rect class="bx" x="10" y="34" width="110" height="40" rx="6"/><text class="soft" x="65" y="59" text-anchor="middle">send batch A</text>
  <rect class="bx-g" x="170" y="34" width="150" height="40" rx="6"/><text class="soft" x="245" y="59" text-anchor="middle">leader stores A</text>
  <rect class="bx-r" x="370" y="34" width="150" height="40" rx="6"/><text class="soft" x="445" y="59" text-anchor="middle">reply is lost</text>
  <rect class="bx" x="570" y="34" width="110" height="40" rx="6"/><text class="soft" x="625" y="59" text-anchor="middle">resend A</text>
  <rect class="bx-r" x="690" y="34" width="60" height="40" rx="6"/><text class="soft bad" x="720" y="59" text-anchor="middle">A, A</text>
  <path class="ln" d="M120 54 L168 54" marker-end="url(#a)"/><path class="ln" d="M320 54 L368 54" marker-end="url(#a)"/><path class="ln" d="M520 54 L568 54" marker-end="url(#a)"/><path class="ln" d="M680 54 L688 54" marker-end="url(#a)"/>
  <text class="lbl" x="10" y="124">with idempotence</text>
  <rect class="bx" x="10" y="136" width="110" height="40" rx="6"/><text class="soft" x="65" y="161" text-anchor="middle">A: id 26, seq 0</text>
  <rect class="bx-g" x="170" y="136" width="150" height="40" rx="6"/><text class="soft" x="245" y="161" text-anchor="middle">leader stores A</text>
  <rect class="bx-r" x="370" y="136" width="150" height="40" rx="6"/><text class="soft" x="445" y="161" text-anchor="middle">reply is lost</text>
  <rect class="bx" x="570" y="136" width="110" height="40" rx="6"/><text class="soft" x="625" y="161" text-anchor="middle">resend: seq 0</text>
  <rect class="bx-g" x="690" y="136" width="60" height="40" rx="6"/><text class="soft" x="720" y="161" text-anchor="middle">A once</text>
  <path class="ln" d="M120 156 L168 156" marker-end="url(#a)"/><path class="ln" d="M320 156 L368 156" marker-end="url(#a)"/><path class="ln" d="M520 156 L568 156" marker-end="url(#a)"/><path class="ln" d="M680 156 L688 156" marker-end="url(#a)"/>
  <text class="soft" x="445" y="208" text-anchor="middle">the leader remembers the last sequence per producer and partition, and drops a repeat</text>
'''
producer = '''
<p>A producer does not send one record at a time. It collects records into a <b>batch</b> for each partition, and sends the batch when it is full (<code>batch.size</code>, 16 KiB by default) or has waited long enough (<code>linger.ms</code>). It can compress the batch. A larger batch and a small wait give throughput; no wait gives the lowest latency for each record. Most producers tune <code>linger.ms</code> first.</p>
<p>The key picks the partition: the producer hashes it and takes the result modulo the number of partitions, so the partition <i>count</i> is part of the address (drill 3).</p>
<h3>Retries, and the duplicate they cause</h3>
<p>If the producer sends a batch and the reply never arrives, it cannot know whether the leader stored it. Resending risks a duplicate; giving up risks a loss. This is the “no third option” of deep dive 02, as it shows up here.</p>
''' + fig(760, 225, "Two rows. Without idempotence: a batch A is sent, the leader stores it, the reply is lost, the producer resends, and A is stored twice. With idempotence: batch A carries producer id 26 and sequence 0, the leader stores it, the reply is lost, the producer resends with sequence 0, and the leader recognises the repeat and keeps A once.",
         retry_svg, "The idempotent producer numbers its batches, so the leader can tell a resend from new data.") + '''
<p>The <b>idempotent producer</b> gives each producer a <b>producer id</b> and numbers every batch per partition. The leader keeps the last sequence numbers it saw, and drops a batch it has already stored. You saw the fields in chapter 2: <code>producerId: 26</code> and <code>baseSequence: 0</code> on the batch with idempotence, <code>-1</code> on the batch without. Since Kafka 3.0 the Java client turns this on by default; it requires <code>acks=all</code>, and lets up to five requests be in flight without losing order. Setting <code>enable.idempotence=false</code>, as the lab did, turns it off.</p>
''' + tbl(["Idempotence covers", "It does not cover"], [
    ["a retry within one producer session, on one partition", "a producer that restarts: it gets a new producer id, so a resend of an old record is a new record"],
    ["the broker keeping a duplicate of what it already stored", "the application sending the same business event twice, from two code paths or two replicas"],
    ["order within a partition despite retries", "order across partitions"],
], hot=(0,)) + mn("It removes duplicates the network makes. The consumer still has to survive duplicates the application makes.") + '''<p><code>delivery.timeout.ms</code> (two minutes by default) is the total time a record may take, retries included. After it, <code>send</code> fails and the application must decide: log, retry from its own outbox, or fail the request. That is why the outbox exists.</p>'''

# ------------------------------------------------------------------ 5 consumer groups
rebal_svg = '''
  <rect class="bx-g" x="20" y="48" width="170" height="64" rx="8"/><text class="lbl" x="105" y="76" text-anchor="middle">poll · work 1</text><text class="soft" x="105" y="98" text-anchor="middle">fast: back in time</text>
  <rect class="bx-r" x="215" y="48" width="230" height="64" rx="8"/><text class="lbl" x="330" y="76" text-anchor="middle">one record, 9 s</text><text class="soft" x="330" y="98" text-anchor="middle">no poll for longer than 6 s</text>
  <rect class="bx-y" x="470" y="48" width="130" height="64" rx="8"/><text class="lbl" x="535" y="76" text-anchor="middle">removed</text><text class="soft" x="535" y="98" text-anchor="middle">partitions revoked</text>
  <rect class="bx" x="625" y="48" width="120" height="64" rx="8"/><text class="lbl" x="685" y="76" text-anchor="middle">rejoin</text><text class="soft" x="685" y="98" text-anchor="middle">same record again</text>
  <path class="ln" d="M190 80 L213 80" marker-end="url(#a)"/><path class="ln" d="M445 80 L468 80" marker-end="url(#a)"/><path class="ln" d="M600 80 L623 80" marker-end="url(#a)"/>
  <text class="soft" x="330" y="142" text-anchor="middle">the commit comes after the work, and fails: the member is already gone</text>
'''
consumers = '''
<p>A <b>consumer group</b> is a set of consumers that share a topic's partitions: each partition goes to one member, and a member may hold several. Each group keeps its own position. That position is an <b>offset</b>, stored by the broker in an internal topic, <code>__consumer_offsets</code>, in the same way as any other data. The distance between the log's end and the group's position is the <b>lag</b>.</p>
<p>The lab publishes 90 more events to <code>orders</code>, lets a consumer of group <code>billing</code> read 60 and stop, and describes the group.</p>
''' + code("05-lag.sh", "a group that stopped partway", LAG_SH, plain=True) + code("output", "kafka-consumer-groups", LAG_OUT, plain=True) + '''
<p>Each partition has its own row. The group is at offset 40 of 40 on partition 0 (no lag), at 20 of 35 on partition 1 (15 behind) and at 0 of 19 on partition 2 (19 behind): 34 events in all. Lag is per partition, and a total can hide that one partition is far behind. The number counts records; to compare it with a promise, convert it to <i>time</i>: 34 records at 100 a second is a third of a second, and 34,000 at the same speed is almost six minutes.</p>
<h3>Committing: before or after the work</h3>
<p>A consumer commits the offset it has finished. The order of “commit” and “do the work” decides what a crash costs, and there is no setting that makes the choice for you.</p>
''' + tbl(["Order", "A crash between the two", "Result"], [
    ["work, then commit", "the work is done, the commit is not", "the record comes again: <b>at least once</b>; the handler must be idempotent"],
    ["commit, then work", "the commit is done, the work is not", "the record is skipped: <b>at most once</b>; work is lost"],
], hot=(0,)) + mn("Auto-commit commits on a timer. It is “commit, then work” for whatever was polled last, so most code needs it off.") + '''
<h3>Rebalances</h3>
<p>When a member joins, leaves or is judged dead, the group <b>rebalances</b>: partitions are reassigned. With the classic protocol and the default eager assignment, every member gives up all its partitions first, and consumption pauses for the whole group. Two timers define “dead”: <code>session.timeout.ms</code>, for the background heartbeat, and <code>max.poll.interval.ms</code>, the longest the application may go between calls to <code>poll</code> (five minutes by default). A slow handler that does not poll in time is treated as dead, even if the process is fine.</p>
''' + fig(760, 165, "A timeline. First a fast poll and a short piece of work, inside the time limit. Then a record that takes nine seconds, with no poll for longer than six seconds, drawn in red. Then the member is removed and its partitions revoked. Then it rejoins and receives the same record again. A note says the commit comes after the work and fails, because the member is already gone.",
         rebal_svg, "A consumer that is alive but slow. It is thrown out of the group, and its record is not committed.") + '''
<p>The lab sets the limit to 6 seconds, sends one job, and makes the handler take 9 seconds.</p>
''' + code("05-slow.py", "a handler slower than the poll limit", SLOW_PY) + code("output", "librdkafka 2.16 / Kafka 4.1.2", SLOW_OUT, plain=True) + '''
<p>The same record comes back every time, and each time it fails to commit. The handler never finishes in time, so the work is done over and over: a loop with no error in the business logic. (The Java client calls it <code>CommitFailedException</code>.) The fix is to keep polling while a long job runs, or lower <code>max.poll.records</code>.</p>
''' + mn("Cheaper rebalances: cooperative assignment, static membership (<code>group.instance.id</code>), and in Kafka 4 the broker-side group protocol (KIP-848).")

# ------------------------------------------------------------------ 6 drills
drills = mn("Drills 2 and 3 were run on the lab cluster. The others follow from the settings in chapters 3 to 5.") + '''
<ul class="drill-index" aria-label="The six drills">
  <li><a href="#drill-1">1 · the sent record that vanished</a></li><li><a href="#drill-2">2 · the slow consumer</a></li><li><a href="#drill-3">3 · more partitions, new homes</a></li>
  <li><a href="#drill-4">4 · the delete nobody saw</a></li><li><a href="#drill-5">5 · the full disk</a></li><li><a href="#drill-6">6 · commit first</a></li>
</ul>
''' + drill(1, "The sent record that vanished", [
    ("Timeline", "<code>orders</code> has replication factor 3 and the producer uses <code>acks=1</code>. Order 42 is written to the leader, on broker 1, which replies “ok”. Four milliseconds later, before the followers fetch it, broker 1 loses power."),
    ("Why", "<code>acks=1</code> means “the leader has it”, and a leader is one machine. The new leader was correctly chosen and simply never held the record. This is not a bug in Kafka; it is the setting doing what it says. Not run in the lab: it needs a hard crash within milliseconds.", True),
    ("What saves you", "<code>acks=all</code> with <code>min.insync.replicas=2</code> and replication factor 3 (the safe row of chapter 3), and idempotence left on, so retries do not duplicate. Add the outbox for the case where even the producer fails."),
], "success is reported by the setting you chose, so choose the one that matches the loss you can accept.") + drill(2, "The slow consumer that never finishes", [
    ("Timeline", "A job consumer takes 9 seconds on a heavy record. Its <code>max.poll.interval.ms</code> is 6 seconds. At 6 seconds the group decides it has left. At 9 seconds it tries to commit and is told it is no longer a member."),
    ("What you see", "In the lab (chapter 5): the same record, <code>offset 0</code>, is delivered at 0.2, 9.2 and 18.2 seconds; every commit fails with <code>UNKNOWN_MEMBER_ID</code>, and each time the partitions are revoked and assigned again.", True),
    ("Why", "Liveness is judged by polling, and the work happens between polls. A slow record, a slow database or a slow downstream call is enough. With several members, each such event also pauses the others (a rebalance storm).", True),
    ("What saves you", "Keep the time between polls short: fewer records per poll, work handed to a worker pool while the loop keeps polling, and the commit made after the worker finishes. Alert on rebalances per hour, and on the same offset being processed twice."),
], "if the work may be slow, do not do it between polls.") + drill(3, "Adding partitions moves the keys", [
    ("Timeline", "The <code>keyed</code> topic has 3 partitions and per-key order depends on them. The team adds 3 more. The lab sends keys 1 to 8 before and after."),
    ("What you see", "Five of the eight keys moved to a new partition: key 1 from partition 0 to 3, key 3 from 2 to 5, key 6 from 1 to 4, and keys 7 and 8 from 0 to 3. Keys 2, 4 and 5 stayed.", True),
    ("Why", "The partition is the key's hash modulo the number of partitions, so changing the count changes where most keys go. An old event for key 1 sits in partition 0; its next one is in partition 3, with a different reader, so a new event can be processed before an older one.", True),
    ("What saves you", "Choose the partition count with headroom at the start (you can add partitions, never remove them). If you must grow, drain the topic first or copy to a new topic with more partitions and switch over. Do not rely on ordering across the change."),
], "the partition count is part of the key's address. Do not change it under live traffic.") + code("04-keys.sh", "keys 1–8 before and after", KEYS_SH, plain=True) + code("output", "three partitions, then six", KEYS_OUT, plain=True) + drill(4, "The delete nobody saw", [
    ("Timeline", "<code>profiles</code> is compacted and a customer is deleted: a tombstone is written. A search index rebuilds from the topic; this week it was down for two days, and <code>delete.retention.ms</code> is 24 hours."),
    ("Why", "A consumer that is gone for longer than <code>delete.retention.ms</code> can miss the tombstone: it keeps the old value in its own copy. The log forgot the delete; the consumer's state did not. (The lab shows the tombstone still present, one second after it was written, and compacted records gone.)", True),
    ("What saves you", "Set <code>delete.retention.ms</code> longer than your longest consumer outage, or make a rebuild start from scratch, not from the old copy. A consumer that restores from a snapshot and then reads the log must read it from before the snapshot's offset."),
], "a tombstone lives for a limited time, so a consumer must be back before it expires, or start again.") + drill(5, "The disk that filled", [
    ("Timeline", "<code>orders</code> keeps 7 days, by time only. A producer bug writes the same order in a loop, 400 times the usual rate, for six hours."),
    ("What saves you", "<code>retention.bytes</code> per topic as a second limit; a quota on each producer (<code>producer_byte_rate</code>); an alert at 70 % disk with a runbook, and one for a sudden jump in bytes in. Capacity plans (chapter 9) include a burst, not only the average."),
], "set a size limit as well as an age limit, and a quota per client.") + drill(6, "Commit first", [
    ("Timeline", "With auto-commit on, a consumer polls 500 records, the timer commits them, and the process is killed during record 120."),
    ("What saves you", "Turn auto-commit off. Commit the offset of the record <i>after</i> its work is stored, ideally in the same transaction as the work (the idempotent consumer's table of deep dive 02)."),
], "commit the offset only after the work it stands for is safely stored.")

# ------------------------------------------------------------------ 7 transactions
tx_svg = '''
  <rect class="bx" x="10" y="30" width="150" height="56" rx="8"/><text class="lbl" x="85" y="54" text-anchor="middle">producer P1</text><text class="soft" x="85" y="74" text-anchor="middle">transactional.id = w</text>
  <rect class="bx-y" x="230" y="30" width="190" height="56" rx="8"/><text class="lbl" x="325" y="54" text-anchor="middle">transaction coordinator</text><text class="soft" x="325" y="74" text-anchor="middle">epoch 4 for w</text>
  <rect class="bx-g" x="490" y="14" width="250" height="40" rx="8"/><text class="soft" x="615" y="39" text-anchor="middle">stock-0: records + commit marker</text>
  <rect class="bx-g" x="490" y="64" width="250" height="40" rx="8"/><text class="soft" x="615" y="89" text-anchor="middle">consumer offsets, same transaction</text>
  <path class="ln" d="M160 58 L228 58" marker-end="url(#a)"/><path class="ln" d="M420 50 L488 36" marker-end="url(#a)"/><path class="ln" d="M420 66 L488 84" marker-end="url(#a)"/>
  <rect class="bx" x="10" y="140" width="150" height="56" rx="8"/><text class="lbl" x="85" y="164" text-anchor="middle">producer P2</text><text class="soft" x="85" y="184" text-anchor="middle">same id, restarted</text>
  <path class="ln-r" d="M160 168 L228 94" marker-end="url(#ar)"/><text class="soft bad" x="325" y="140" text-anchor="middle">init → epoch 5: P1 is fenced</text>
  <text class="soft" x="615" y="150" text-anchor="middle">P1's next write or commit is rejected</text>
'''
transactions = '''
<p>Chapter 4's idempotence stops duplicates within one producer. The next problem is a loop that reads from one topic and writes to another: read an order event, write a stock change. If the process dies between “write the stock change” and “commit that I read the order”, the order is read again and the stock change is written twice. A <b>transaction</b> makes the write and the offset commit one atomic step.</p>
''' + fig(760, 215, "Top: producer P1, with transactional id w, talks to the transaction coordinator, which holds epoch 4 for w. P1's records and a commit marker go to the stock topic, and the consumer offsets are committed in the same transaction. Bottom: a restarted producer P2 with the same id calls init, the epoch becomes 5, and P1 is fenced: its next write or commit is rejected.",
         tx_svg, "A transaction spans the output records and the consumer offsets. A second producer with the same id fences the first.") + '''
<p>A <b>transactional producer</b> has a <code>transactional.id</code>. It <b>begins</b>, writes to any number of partitions (and may add the offsets of the input it consumed), then <b>commits</b> or <b>aborts</b>. Consumers set <code>isolation.level=read_committed</code> and skip records of open and aborted transactions. The lab runs this on <code>stock</code>.</p>
''' + code("07-transactions.py", "open, abort, commit, fence", TX_PY) + code("output", "librdkafka 2.16 / Kafka 4.1.2", TX_OUT, plain=True) + '''
<p>Read the four lines in order. While the transaction is open, a <code>read_committed</code> consumer sees nothing, and a <code>read_uncommitted</code> one sees <code>-2</code> and <code>-3</code>. After one aborted and one committed transaction, only <code>-1</code> is visible. Aborted records stay in the log; consumers filter them. And when a second producer started with the same <code>transactional.id</code>, the first was <b>fenced</b>: its commit was rejected (<code>_FENCED</code>), so a “zombie” left over from a slow restart cannot write behind the new one's back.</p>
''' + tbl(["Transactions give you", "They do not give you"], [
    ["a write to several partitions that is all or nothing", "any effect outside Kafka: an email, a payment, a database row"],
    ["a consumer's offset and the output record in one step: exactly-once <i>inside</i> a read–process–write loop between topics", "exactly-once for a consumer that writes to a database; that still needs the idempotent consumer"],
    ["fencing of old instances by epoch", "free speed: each commit adds round trips and a marker record"],
], hot=(1,)) + mn("“Exactly-once” in Kafka's documentation means this loop. For anything outside the cluster, the answer is still deep dive 02: make the repeat harmless.") + full('''<p>Stream processing is the natural use: Kafka Streams turns it on with <code>processing.guarantee=<wbr>exactly_once_v2</code>. For a plain consumer writing to PostgreSQL it does not help; the table of processed event ids in the same database transaction does. Keep transactions short: each adds round trips and a marker, and one long-open transaction holds back every <code>read_committed</code> consumer.</p>''')

# ------------------------------------------------------------------ 8 schemas
schemas = '''
<p>A Kafka topic is a public interface that many teams read, often years later, and the broker does not look inside a record. A producer that renames a field breaks every consumer at once, in production, with no compiler to say so. Deep dive 02 gave the rule: add optional fields freely, never remove or rename without a new version. A <b>schema registry</b> turns the rule into a check.</p>
<p>The producer registers its schema (Avro, Protobuf or JSON Schema) with a service and sends the schema's id in the first bytes of each record, so the record stays small and the consumer can look up how to read it. The registry holds a <b>compatibility mode</b> per topic (more exactly, per subject) and rejects a new schema that breaks it. The modes answer one question, <i>who must be upgraded first?</i></p>
''' + tbl(["Mode", "Meaning", "Upgrade first"], [
    ["<b>BACKWARD</b> (the usual default)", "a consumer on the new schema can read old data", "consumers, then producers"],
    ["<b>FORWARD</b>", "a consumer on the old schema can read new data", "producers, then consumers"],
    ["<b>FULL</b>", "both of the above", "any order"],
    ["<b>…_TRANSITIVE</b>", "the same, against every earlier version, not only the last", "needed when old data stays in the topic for years"],
]) + mn("Compaction and long retention keep very old records alive. Transitive modes are for topics where a new consumer will read all of history.") + '''
<h3>Which changes are safe, for Avro</h3>
''' + tbl(["Change", "Backward", "Forward", "Full"], [
    ["add a field <b>with a default</b>", "safe", "safe", "safe"],
    ["add a field with no default", "<b>breaks</b>: a new reader has no value for old data", "safe", "breaks"],
    ["remove a field that had a default", "safe", "safe", "safe"],
    ["remove a field with no default", "safe", "<b>breaks</b>: an old reader needs it", "breaks"],
    ["rename a field", "breaks", "breaks", "breaks"],
    ["change a type (a string to a number)", "breaks", "breaks", "breaks"],
], hot=(0,)) + '''<p>A rename or a type change needs three releases: add the new field with a default, move readers over, remove the old one. The breakage to fear is <b>meaning</b>: a field that keeps its name and type but changes what it holds (“amount” in cents becomes euros). No registry sees that; it needs a new field or topic.</p>
''' + '''<p>When a change cannot be made compatible, write a new topic (<code>orders.v2</code>) beside the old one, move consumers over one by one, and remove the old topic when the last has gone. It is also the only safe way to change the key or partition count of a live topic.</p>'''

# ------------------------------------------------------------------ 9 sizing and running
numbers = '''
<p>Ledgerly's cousin, the mug shop of deep dive 02, takes 2,000 orders a minute at its peak. Each order event is about 1 KB. Work out what the cluster must hold, and keep the sums in the design document, where someone will look when it grows.</p>
''' + tbl(["Question", "Sum", "Answer"], [
    ["Writes per second", "2,000 ÷ 60", "about 33 events, 33 KB a second"],
    ["Data per day", "33 KB × 86,400", "about 2.9 GB"],
    ["Seven days, one copy", "2.9 GB × 7", "about 20 GB"],
    ["With replication factor 3", "20 GB × 3", "about 60 GB across the cluster, 20 GB per broker with three brokers"],
    ["With room for a burst and for growth", "× 3 on disk", "plan for about 180 GB of disk across the cluster, and alert at 70 %"],
], hot=(3,)) + mn("At Larder's volume the cross-zone Kafka traffic came to about €700 a month (the casebook, ch. 23). The mug shop's is a few euros. The sum is the same; the volume is not.") + '''
<h3>How many partitions</h3>
<p>The throughput here is tiny, so throughput does not decide. The <b>ceiling on parallel consumers</b> does: a group can use at most one consumer per partition. If the slowest consumer handles 50 events a second and the peak is 33, one consumer would do, but the team wants to be able to run 12 for a backfill. So the count is at least 12, and with the rule that you can add but never remove, and that adding moves keys (drill 3), the team chooses 24 at the start. More partitions cost more files and longer leader elections, which is small at this scale.</p>
<h3>Lag as time</h3>
<p>Lag in records means little. Divide by the rate at which the consumers drain it. If 5,000 records are waiting, producers add 33 a second and consumers can read 100 a second, the backlog shrinks by 67 a second and clears in 5,000 ÷ 67 ≈ <b>75 seconds</b>. If the consumers can read only 30 a second, the backlog <i>grows</i> by 3 a second and never clears. That second case is the one to alert on: “time to drain is infinite”.</p>
''' + tbl(["Watch", "Why", "Alert when"], [
    ["<b>Under-replicated partitions</b>", "a replica fell behind or a broker is down", "above zero for more than a few minutes"],
    ["<b>Consumer lag, as time to drain</b>", "the real promise: how stale is the reader", "drain time is longer than your freshness target, or the backlog is growing"],
    ["<b>Request latency, produce and fetch (99th)</b>", "a slow disk or a saturated broker shows here first", "above its normal band for a sustained period"],
], hot=(0, 1)) + '''<p><b>When lag climbs:</b> is it one partition (a hot key or stuck record) or all (slow or too few consumers)? Is the group rebalancing (drill 2)? Is the handler slow, or the broker? Add consumers only up to the partition count.</p>'''

# ------------------------------------------------------------------ 10 tools, lab, checklist
CLUSTER_SH = r'''
#!/bin/bash
# three combined broker+controller nodes on one machine (KRaft, Kafka 4.1)
set -e
K=/var/tmp/kafka/kafka_2.13-4.1.2
export KAFKA_HEAP_OPTS="-Xmx400m -Xms200m"
ID=$($K/bin/kafka-storage.sh random-uuid 2>/dev/null | tail -1)
for n in 1 2 3; do
  b=$(( (n-1)*100 ))
  cat > /var/tmp/kafka/node$n.properties <<P
process.roles=broker,controller
node.id=$n
controller.quorum.voters=1@localhost:9093,2@localhost:9193,3@localhost:9293
listeners=PLAINTEXT://localhost:$((9092+b)),CONTROLLER://localhost:$((9093+b))
advertised.listeners=PLAINTEXT://localhost:$((9092+b))
controller.listener.names=CONTROLLER
inter.broker.listener.name=PLAINTEXT
log.dirs=/var/tmp/kafka/data$n
offsets.topic.replication.factor=3
transaction.state.log.replication.factor=3
transaction.state.log.min.isr=2
min.insync.replicas=2
default.replication.factor=3
num.partitions=3
group.initial.rebalance.delay.ms=0
P
  $K/bin/kafka-storage.sh format -t $ID -c /var/tmp/kafka/node$n.properties 2>&1 | grep -i "formatting" | head -1
done

# start.sh
#!/bin/bash
K=/var/tmp/kafka/kafka_2.13-4.1.2
export KAFKA_HEAP_OPTS="-Xmx400m -Xms200m"
n=$1
nohup $K/bin/kafka-server-start.sh /var/tmp/kafka/node$n.properties > /var/tmp/kafka/broker$n.log 2>&1 &
'''
tools = '''
<h3>Beyond the basics, and tools</h3>
''' + tbl(["Need", "Tool", "What it does, and what it leaves to you"], [
    ["Move data in and out without writing code", "Kafka Connect, with Debezium for change data capture", "runs connectors with offsets and retries; you still design the topics and the key, and the schema's evolution"],
    ["Run it as a service", "Amazon MSK, Confluent Cloud, Azure Event Hubs (Kafka endpoint), Redpanda", "brokers, upgrades and disks; still yours: topic design, keys, quotas and the consumer code"],
]) + mn("A managed service takes brokers off your plate. Drills 2, 3 and 6 stay on yours.") + '''
<h3>Lab</h3>
<p>The experiments in chapters 2 to 7 ran on a three-node cluster on one machine: Apache Kafka 4.1.2, three nodes that are each broker and controller, Java 21, and the <code>confluent-kafka</code> 2.16 client for the Python scripts. Replication factor is 3 and <code>min.insync.replicas</code> is 2. This is the script that built it, and the one that started a node. Every command output above is from this cluster, with only <code>Picked up…</code> Java notices and some status lines left out.</p>
''' + code("mkcluster.sh and start.sh", "three nodes, KRaft", CLUSTER_SH, plain=True) + '''
<p>Limit: three nodes on one machine show the protocol, not the speed or failures of real racks. Drill 1 (a leader crash right after an <code>acks=1</code> reply) was not run.</p>
<p>Now a design exercise, for the mug shop's <code>orders</code> topic and the topics around it.</p>
<ol class="keep">
  <li>The search service needs the latest state of each order. The audit team needs every event for seven years. Is that one topic or two, and with which cleanup policies?</li>
  <li>The packing service reads <code>orders</code>, writes <code>pick-tasks</code>, and must never create two pick tasks for one order. Do you need Kafka transactions? What if it also writes a row to PostgreSQL?</li>
</ol>
<div class="check quiz"><h3>model answer</h3>
<details><summary>1 · One topic or two</summary><p>Two. A compacted topic keyed by order id holds the current state for search, and a topic with long retention, or tiered storage, holds the full event history for audit. A compacted topic loses intermediate events, so it cannot be the audit trail. Both can be fed from the same producer, or one derived from the other.</p></details>
<details><summary>2 · Transactions or not</summary><p>For read orders, write pick tasks, a transaction commits the pick tasks and the consumer offset together: no duplicates inside Kafka. If the service also writes to PostgreSQL, Kafka's transaction does not cover it: use a processed-events table in the same database transaction as the row, or an outbox for the pick task.</p></details>
</div>
<h3>The review checklist</h3>
''' + checklist([
    ("Topic design", ["The key is chosen for ordering and spread, and will not change", "The partition count has headroom, because it can only grow and growing moves keys", "Retention is set by age and size; compaction only where the topic is state", "Tombstone retention is longer than the longest consumer outage"]),
    ("Durability", ["Replication factor 3, <code>min.insync.replicas</code> 2, producers on <code>acks=all</code>", "Idempotence is on, and unclean leader election is off for data that matters", "Producers have a delivery timeout and a plan for failure, such as an outbox"]),
    ("Consumers", ["Auto-commit is off; the offset is committed after the work is stored", "Time between polls is shorter than <code>max.poll.interval.ms</code>, with margin", "Handlers are idempotent; static membership and cooperative assignment where deploys roll", "Failed records go to a dead-letter topic with an owner"]),
    ("Transactions", ["Used for read–process–write between topics, not as a way to cover a database", "Transactions are short and <code>transaction.timeout.ms</code> fits them", "Consumers of transactional topics use <code>read_committed</code>"]),
    ("Contracts", ["Schemas are in a registry with a compatibility mode chosen on purpose", "A change of meaning gets a new field or a new topic", "Compatibility is checked in the producer's build"]),
    ("Running it", ["Alerts on under-replicated partitions, drain time, latency, disk and rebalances", "Quotas per client, and a size limit per topic", "Capacity sums are written down, with a burst, and reviewed when volume doubles"]),
])

# ------------------------------------------------------------------ the dive
DIVE = dict(
    slug="kafka-log", no=17, title="Kafka, the Log Underneath",
    sub="Brokers, partitions and consumer groups, and what each setting really promises when something goes wrong.",
    summary="A deep dive on Apache Kafka: the log on disk with retention and compaction, replication and the in-sync replicas, the producer and idempotence, consumer groups and rebalances, six failure drills, transactions and the limits of exactly-once, schemas and compatibility, sizing and operations, and a lab run on a three-node KRaft cluster.",
    builds_on="Vol. 1, notes 06, 07, 11, 12 and deep dive 02",
    builds_on_links=[("Reliable Messaging (deep dive 02)", "../reliable-messaging/index.html"), ("Publish–Subscribe", "../../distributed/notes/publish-subscribe.html"),
                     ("Competing Consumers", "../../distributed/notes/competing-consumers.html"), ("Change Data Capture", "../../data/notes/change-data-capture.html")],
    notes=[],
    facts=[("Example", "order 42 on the <code>orders</code> topic")],
    blurb="The log on disk, replication and acks, idempotent producers, consumer groups and rebalances, six failure drills, transactions, schema compatibility, all run on a three-node cluster.",
    chapters=[
        dict(id="recap", nav="Recap", title="Reliable messaging in sixty seconds, and what this adds",
             gist="Deep dive 02 gave the rules for reliable messaging: at-least-once delivery, order per key, versions in events, watching lag. This dive opens the broker, takes Kafka as the example, and traces each rule to a setting. Kafka is a log with positions, not a task queue.",
             body=recap),
        dict(id="log", nav="The log", title="The log on disk",
             gist="A partition is a directory of append-only segment files, named by their first offset, with an index each. Retention deletes whole closed files, and compaction keeps the latest record per key, with tombstones for deletes. Only closed segments are cleaned.",
             body=log,
             check=[("Why can retention not delete part of the active segment?", "Retention and compaction work on whole closed files. The active segment is still being appended to, so it is never deleted or compacted."),
                    ("A compacted topic holds u1:v1, u1:v2, u1:v3. What does it hold after cleaning, and what are its offsets?", "Only u1:v3, at its original offset 2. Offsets are not renumbered, so there are gaps.")]),
        dict(id="replication", nav="Replication", title="Replication, leaders and the ISR",
             gist="A partition has a leader and followers; the in-sync replicas are those keeping up, and consumers read only up to the high watermark. acks says how many must have the record, replication.factor how many copies exist, and min.insync.replicas how small the ISR may get before acks=all writes are refused.",
             body=replication,
             check=[("With replication factor 3, min.insync.replicas 3 and one broker stopped, what happens to an acks=all write?", "It fails with NotEnoughReplicas, because the ISR has 2 members and the minimum is 3."),
                    ("Why does acks=all not mean “every replica”?", "It means every replica currently in the ISR, and the ISR can shrink; min.insync.replicas is the floor.")]),
        dict(id="producer", nav="Producer", title="The producer, in depth",
             gist="The producer batches by partition, trading latency for throughput with linger.ms and batch size, and picks the partition from the key hash and the partition count. A lost reply forces a resend; the idempotent producer numbers batches so the leader can drop a repeat, but only within one producer's session.",
             body=producer,
             check=[("What do producerId and baseSequence on a batch do?", "They let the leader recognise a resend from the same producer on the same partition and keep it once."),
                    ("A producer restarts and resends an old event. Does idempotence stop the duplicate?", "No. The restarted producer has a new producer id, so the resend is a new record.")]),
        dict(id="consumers", nav="Consumer groups", title="Consumer groups and rebalances",
             gist="A group shares a topic's partitions, one member per partition, and its position is an offset stored by the broker. Commit after the work for at-least-once. A member that does not poll within max.poll.interval.ms is removed and its record comes again; the lab shows the same record failing to commit three times.",
             body=consumers,
             check=[("Why is lag in records a poor alert?", "It depends on how fast consumers drain it. Divide by the drain rate to get time, and alert when the time exceeds the freshness target or the backlog is growing."),
                    ("A handler needs 9 seconds and max.poll.interval.ms is 6 seconds. What happens?", "The consumer is removed from the group, its commit fails, and the same record is delivered again, over and over.")]),
        dict(id="drills", nav="Failure drills", title="Failure drills",
             gist="Six ways a Kafka design hurts: a record lost with acks=1, a slow consumer that never commits, partitions added and keys moved, a delete the consumer never saw, a full disk, and a commit before the work. Drills 2 and 3 were run on the lab cluster.",
             body=drills,
             check=[("In the lab, how many of eight keys moved when partitions went from 3 to 6?", "Five: keys 1, 3, 6, 7 and 8."),
                    ("Why does a size limit matter as well as an age limit?", "A burst of writes can fill the disks well inside the retention period, and replication puts the same data on every broker.")]),
        dict(id="transactions", nav="Transactions", title="Transactions: the hard problem",
             gist="A transaction makes writes to several partitions and the consumer's offset commit one atomic step; read_committed consumers skip open and aborted records, and a new producer with the same transactional.id fences the old one. It is exactly-once inside a topic-to-topic loop, and nothing outside Kafka.",
             body=transactions,
             check=[("A consumer reads from Kafka and writes to PostgreSQL. Do Kafka transactions make it exactly-once?", "No. The effect is outside Kafka. Use a processed-events table in the same database transaction."),
                    ("What does fencing protect against?", "A slow-to-die old producer writing behind its replacement: the bumped epoch makes its writes and commit fail.")]),
        dict(id="schemas", nav="Schemas", title="Schemas and compatibility",
             gist="A registry stores each schema and rejects a new one that breaks the topic's compatibility mode. BACKWARD means upgrade consumers first, FORWARD producers first. Adding a field with a default is safe; renames and type changes need a new field or topic; a change of meaning is invisible to any registry.",
             body=schemas,
             check=[("Under BACKWARD compatibility, which do you upgrade first?", "Consumers: a new-schema consumer can read old data."),
                    ("Is it safe to add a field with no default under BACKWARD?", "No. A new reader has no value for old records that lack the field.")]),
        dict(id="running", nav="Running it", title="Sizing, numbers and running it",
             gist="Size from events per second times size, times days, times replicas, and then add room for a burst. The partition count is set by the consumer parallelism you want, with headroom, since it can only grow. Alert on under-replicated partitions, time to drain, latency, disk and rebalances.",
             body=numbers,
             check=[("Backlog 5,000, producers add 33 a second, consumers read 100 a second. How long to clear?", "About 75 seconds: 5,000 divided by 67."),
                    ("Why is drain time better than lag as an alert?", "It turns records into time and shows when the backlog will never clear.")]),
        dict(id="tools", nav="Tools & lab", title="Beyond the basics, a lab and the checklist",
             gist="Connect and Debezium move data in and out, Streams and Flink process it, MirrorMaker copies it between clusters, and managed services run the brokers; topic design, keys and consumer code stay yours. The lab cluster is three KRaft nodes, and the checklist turns the dive into review questions.",
             body=tools),
    ],
    sources="The Apache Kafka documentation for 4.1, especially the design, replication, producer, consumer and transactions sections, and KIP-98 (idempotence and transactions), KIP-848 (the new consumer group protocol), KIP-932 (share groups) and KIP-966 (eligible leader replicas). Neha Narkhede, Gwen Shapira and Todd Palino, <i>Kafka: The Definitive Guide</i> (2nd ed., 2021). Martin Kleppmann, <i>Designing Data-Intensive Applications</i> (2017), chapter 11. The Confluent documentation on Schema Registry schema evolution and compatibility.",
)
