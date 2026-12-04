"""Lab 22: what a scheduled job should report. Writes a textfile that the node exporter's textfile collector serves.
Usage: ch22_job.py DIR JOBNAME ITEMS_PROCESSED [fail]   (a nightly payouts run that pays ITEMS_PROCESSED venues)"""
import os, sys, tempfile, time
d, job, items = sys.argv[1], sys.argv[2], int(sys.argv[3]); failed = len(sys.argv) > 4
now = time.time()
lines = [f'# HELP stagedoor_job_last_run_timestamp_seconds When the job last ran, whatever the result.',
         '# TYPE stagedoor_job_last_run_timestamp_seconds gauge',
         f'stagedoor_job_last_run_timestamp_seconds{{job="{job}"}} {now:.0f}',
         '# HELP stagedoor_job_items_processed Items the last run processed.', '# TYPE stagedoor_job_items_processed gauge',
         f'stagedoor_job_items_processed{{job="{job}"}} {items}']
path = os.path.join(d, f"{job}.prom"); last_ok = None
if os.path.exists(path):                                            # carry the previous success time forward: a failed run must not erase it
    for l in open(path):
        if l.startswith("stagedoor_job_last_success_timestamp_seconds"): last_ok = float(l.split()[-1])
if not failed: last_ok = now
if last_ok is not None:
    lines += ['# HELP stagedoor_job_last_success_timestamp_seconds When the job last finished successfully.', '# TYPE stagedoor_job_last_success_timestamp_seconds gauge',
              f'stagedoor_job_last_success_timestamp_seconds{{job="{job}"}} {last_ok:.0f}']
fd, tmp = tempfile.mkstemp(dir=d, suffix=".tmp")
with os.fdopen(fd, "w") as f: f.write("\n".join(lines) + "\n")
os.rename(tmp, path)                      # atomic: the exporter never reads half a file
print(f"{job}: wrote {len(lines)} lines ({'failed' if failed else 'ok'}, {items} items)")
