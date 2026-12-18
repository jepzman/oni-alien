# burn.py · Chapter 13: how long do CPU-bound requests take under a CPU limit?
# Four worker processes (like four web-server workers) each handle requests that need WORK_MS of CPU.
import multiprocessing as mp, os, statistics, time

WORK_MS = float(os.environ.get("WORK_MS", "20"))      # CPU time one request needs
PER_WORKER = int(os.environ.get("PER_WORKER", "25"))  # requests per worker
WORKERS = int(os.environ.get("WORKERS", "4"))


def handle_requests(out):
    for _ in range(PER_WORKER):
        start, cpu_end = time.perf_counter(), time.process_time() + WORK_MS / 1000
        while time.process_time() < cpu_end:          # burn CPU until this request's work is done
            pass
        out.put((time.perf_counter() - start) * 1000)


if __name__ == "__main__":
    q = mp.Queue()
    began = time.perf_counter()
    procs = [mp.Process(target=handle_requests, args=(q,)) for _ in range(WORKERS)]
    for p in procs:
        p.start()
    lat = sorted(q.get() for _ in range(WORKERS * PER_WORKER))
    for p in procs:
        p.join()
    p99 = lat[int(len(lat) * 0.99) - 1]
    print(f"{len(lat)} requests of {WORK_MS:.0f} ms CPU in {time.perf_counter() - began:.1f} s: "
          f"median {statistics.median(lat):.0f} ms, p99 {p99:.0f} ms, worst {lat[-1]:.0f} ms")
