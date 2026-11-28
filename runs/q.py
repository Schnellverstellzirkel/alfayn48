#!/usr/bin/env python3
"""runs/q.py: the job planner of this machine (8 cores with 2 threads each, 30 GB of memory, one 8 GB GPU).

Every job declares what it needs: cores, memory, GPU memory, and a value. The daemon starts a job only when all of it
is free, highest value first. A started job is pinned to its own cores (taskset), gets as many worker threads as it has
CPUs (RAYON_NUM_THREADS), runs at nice 10, and sits in its own cgroup with a memory cap (systemd-run --user --scope,
no root needed), so a job that outgrows its declaration dies alone. When a job ends, its measured cost (wall time,
CPU time, peak memory, CPU use of its threads) goes to runs/q/ledger.jsonl, and the next plan uses measured numbers.

  q.py add NAME --cores C [--membound | --low] [--filler] --ram GB [--gpu MIB] [--disk GB] [--value V] [--after NAME]... [--out F] [--err F]
                [--env K=V]... [--kind K] [--nocap] [--mark] -- COMMAND ARGS...
  q.py adopt NAME --pid PID --cores C [--smt] --ram GB [--gpu MIB]     a job started outside: pin it, count it
  q.py status [-v]            what runs (with its CPU use and last output line), what waits and why, what is idle
  q.py cancel NAME            drop a queued job, or stop a running one (its whole cgroup)
  q.py set NAME [--ram GB] [--value V] [--filler 0|1]   change the declared memory or the value of a queued or running job. For a
  q.py ack NAME|ROLE|all   clear FAILED entries (cap kills, signals, failures nobody waited for) from the ALARM line
                              running job only the accounting changes (for example a trainer whose side evaluation
                              skips its turn by itself when memory is short), its cap stays.
  q.py ledger [KIND]          measured costs of finished jobs
  q.py util [HOURS]           idle fractions from the utilisation log (runs/q/util.jsonl, one line a minute)
  q.py history [HOURS]        idle fractions rebuilt from the jobs (before the log existed)
  q.py alarm                  the idle-agent alarm alone (empty when none)
  q.py daemon                 the scheduler loop (one instance; start it with `q.py start`)
  q.py start                  start the daemon in the background if none runs (any role; the running jobs are taken back)
  q.py reload                 the running daemon starts again from the current runs/q.py and keeps its jobs (same process)

Three kinds of job (since 2026-11-17 21:40):
  normal   whole cores of its own, as declared. Among equal values the role that holds the fewest cores goes first, then the
           oldest job. A job that has waited AGE seconds for cores
           goes first: no later job may take cores until it has started (before, an 8-core request never started while two
           4-core streams took turns).
  --short  the fast lane: at most 2 cores, killed after SHORT_LIMIT seconds, starts at once even when every core is given out
           (it then shares the cores of the largest running job, at a better nice value). At most SHORT_MAX at a time.
  --quiet  a benchmark window: the job gets the whole machine (8 cores, both threads) and every other job is frozen
           (systemctl --user freeze on its scope) until it ends. Killed after QUIET_LIMIT seconds; windows are QUIET_EVERY
           seconds apart at least. The frozen jobs are always resumed: by the daemon when the job ends, when the daemon is
           stopped or starts, and by a separate watchdog process QUIET_LIMIT + 10 s after the freeze whatever happens.

Cores on loan (2026-11-18): a normal job whose role holds no core and that has waited LOAN_AFTER seconds for cores alone
borrows them from the running jobs of the role that holds the most: the lender's threads are pinned to its other cores
(taskset on every process of its cgroup) and get the lent cores back when the borrower ends. A lender keeps at least
two thirds of its cores (half for a job of 2 cores) and nothing stops; it only runs on fewer cores for that time. Jobs
with the GPU, benchmark windows, short jobs and jobs added with --timed (they measure wall time) never lend.

Floors and the GPU (2026-11-19, after the GPU stood idle for ten minutes while one role held five cores): every role
has a floor of cores (FLOOR: net 6, tech 1, speed 1). Cores above a floor are used by whoever asks, but a queued job
whose role holds less than its floor takes them back after CLAIM_AFTER seconds (30), as far as its role's floor goes.
And a queued job that asks for the GPU while the GPU has room for it never waits for a core: it takes one at once. The
cores come from the running jobs of the roles that hold more than their floor (the job of lowest value first, then the
role furthest above its floor, then the youngest job; a role is never taken under its floor), and for a GPU job, when no
role is above its floor, from the jobs of its own role. A job of several cores is pinned to fewer (it keeps one); a job
of one core goes on to share the cores of another job of its role ("parked"). Nothing stops. Jobs with the GPU,
benchmark windows, short and low jobs, adopted jobs and jobs added with --timed give nothing. When cores are free again
and no queued job waits for cores, the jobs that gave cores get them back, parked jobs first.

The system disk (2026-11-19, after / was full at 14:43 from 125 GB of round files in one scratch directory): the header
shows the free space of / beside the data disk; no job starts while / has under SYS_RESERVE GB free (30), and the
reason names the largest scratch directories; a header line names every scratch directory above SCRATCH_WARN GB (40).
The sizes come from a `du` that the daemon starts in the background every 5 minutes (every minute when / is low).
A full disk no longer kills the daemon (it died at 14:43 in save()): a write that fails is logged and tried again, the
daemon keeps its own state of the queue until it can be written, and an error inside one plan is logged and the next
plan runs. A daemon that is down shows at the start of the status header (so in the pulse line), and any role
restarts it with `python3 runs/q.py start` (it takes the running jobs back).

The GPU (2026-11-19 15:30, after three flight runs died with "CUDA error 2 in alloc" beside another flight): a job
that has started takes its GPU memory only after its load (20 s for the big network), and the card looked free
meanwhile. Now the memory a running job declared and has not taken yet is counted as taken: a new GPU job starts only
if the card's free memory less those promises covers it. What a job's processes really hold is read from nvidia-smi;
a job that holds over 10% more than it declared is logged with a warning and counted with the real figure.

Jobs that yield (--yield, 2026-11-19 16:05, after a 7 GB check of the speed agent kept a flight of the networks agent
out of the free GPU for two minutes: the memory budget was full). A job added with --yield gives way to the GPU:
(1) it does not start while that would leave too little of the memory budget for the GPU job of another role that is
queued, or that ended in the last 30 minutes while none runs now (the next one of a series); (2) when a queued GPU job
has room on the card and waits for memory, the planner stops the yielding jobs (newest first) and puts them back in the
queue; they start again from the beginning when there is room. For restartable work only (checks, timings).

Memory that is promised and shares that are proven (2026-11-20 00:20). Seen at 00:12:53: one job ended and two jobs
started in the same tick, each tested against the same available memory, and both declared --shared f94:6 while their
program (a luck built before the shared network) held the network in private memory; free fell to 0 GB available.
Now (1) a job that started in the last 2 minutes and holds less than its private memory (declared less a proven share) has
the rest counted as taken; (2) a share is proven when the job's processes map files of the shared copies (RssFile of 1
GB or more) within 60 s of the start; only a proven share lowers the need of a new job with the same KEY; a share that is not proven
after 60 s is dropped from the budget too, with a WARNING in the log;
(3) a job starts only if the available memory, less the shared networks held and the promises, covers its private
memory plus 3 GB.

The GPU first (2026-11-19 20:25, the coordinator's rule): while a GPU job is queued and the card has room for it, no
CPU job of the normal lane starts if that would leave too little of the memory budget for the GPU job, whatever its
role. Seen at 20:14: a GPU job of the networks agent waited for memory with the card idle while CPU jobs held the budget.

Shared memory (--shared KEY:GB, 2026-11-19 20:00, with runs/speed_apply_sharednet.py): KEY:GB of the job's declared
memory is a network mapped from its shared copy on the data disk (KEY names the network, for example f94:6). The
kernel holds one copy of it for all the jobs that map it, so the budget counts GB once per KEY among the running jobs,
and a job whose KEY is held already needs only its other memory to be available. The pages of a shared network are
page cache, which the kernel reports as available: the available memory is read less the GB of the KEYs held.

Fillers (--filler, 2026-11-21, scheduling agent; seen that day: seven 8.5-hour d8 game jobs held 7 cores at one thread
each, a GPU job waited 73 minutes on their declared memory, and a GPU claim took the cores of a real run instead of theirs).
A filler is work that may wait: it sorts after every other job, it does not start while a job that is not a filler waits
for cores, and when such a job waits for cores the planner pauses fillers (newest first) with `systemctl --user freeze`
on their scope: their processes stop where they are, keep their memory, and their cores go to the waiting job at once.
When cores are free again and no other job waits for them, the paused fillers are resumed (oldest first) on free cores.
Nothing is lost. A paused filler keeps its memory, so it stays in the memory budget. A filler added with --yield also
gives way on memory: a job that is not a filler and waits for memory or the GPU stops it, and it goes back to the queue.
`q.py set NAME --filler 1` marks a running job as a filler.

Value reserves the budget (2026-11-21): a queued job that waits for the memory budget or memory keeps what it lacks from
every job of lower value (fillers count as the lowest). Before, a 13 GB job of value 55 never fitted while 10 GB jobs of
value 50 started one after the other in the room it needed.

Measured budget and its guards (2026-11-21 14:00, the coordinator's rules; at 13:31 the budget read 28 of 28 GB declared
while the jobs held about 14 GB and a GPU job and seven small jobs waited on it):
(1) a running job counts in the budget at its measured peak plus 1 GB or 20% of the peak, whichever is smaller (since
    14:15), once that peak has not grown for
    PEAK_STABLE seconds (600); before that, and never above it, at its declaration. Its cap stays its declaration.
(2) RESERVE (4 GB) of real available memory stays free at every start; when the available memory falls under LOW_MEM
    (4 GB), the planner pauses fillers (one a plan, newest first) and no job starts; they resume above LOW_MEM + 2.
(3) jobs above HEAVY GB (4) declared are heavy (the GPU player of 6 GB shared f94 plus its own memory is one). Since 15:45
    (the coordinator): one GPU heavy job may run beside one CPU heavy job, never two of a kind, and the second one starts
    only if MemAvailable, less what the running non-filler jobs may still grow to their measured peaks, less its own
    declared memory (a shared network held already counts once), leaves LOW_MEM GB (formula of 17:05). A heavy GPU job that waits a moment (cores, memory)
    with room on the card keeps heavy CPU jobs from starting before it. Short and benchmark jobs too.

Utilisation log (2026-11-21): every UTIL_EVERY seconds the daemon appends one line to runs/q/util.jsonl: the busy CPU
threads of the machine and of each role, the cores each role holds, the GPU's use and memory, the memory and disk, what
waits. `q.py util [HOURS]` prints the idle fractions; `q.py history [HOURS]` rebuilds them from the jobs before the log.

Cores: a job gets whole cores, and both threads of each (since 2026-11-18 12:40; --smt is still accepted and means the
same). A job that is bound by memory latency (the search of the big network: it gains nothing from the second thread,
journal 2026-11-11) says --membound and runs one thread per core (CPU 2k of core k). The second threads of its cores
are idle and are lent: a short job takes them first, and a job added with --low runs on them only (it holds no core,
waits until enough of them are idle, has no time limit and the lowest priority; --cores is then a count of threads).
Memory (since 2026-11-21 17:10, the coordinator: one formula decides every start): MemAvailable less the growth room of
the running non-filler jobs (up to the cap while a peak is young, up to the peak once it has not grown for 10 minutes)
less the new job's declared memory (a shared network counts once) must leave LOW_MEM GB (4). The declared sum of the
running jobs (BUDGET 28) is shown in the status line only. The cap counts the job's page cache too; the kernel reclaims that first.
"""
import sys, os, json, time, fcntl, subprocess, signal, shlex, select

ROOT = '/home/amipo/workspace/alfayn48'
Q = os.environ.get('G2048_Q', ROOT + '/runs/q')   # G2048_Q: another state directory, for tests of the planner itself
NCORES, BUDGET, RESERVE, GPU_MARGIN, TICK = 8, 28.0, 4.0, 300, 5   # 28 since 2026-11-13; RESERVE 4 since 2026-11-21 14:00 (was 3), with the measured budget
DISK, DISK_RESERVE = '/mnt/steamlibrary', 10.0
SYS_DISK, SYS_RESERVE = '/', float(os.environ.get('G2048_Q_SYSRESERVE', 30))      # no job starts with less free space on the system disk
SCRATCH = os.environ.get('G2048_Q_SCRATCH', '/tmp/g2048*')                         # scratch folders on the system disk
SCRATCH_WARN, SCRATCH_EVERY = float(os.environ.get('G2048_Q_SCRATCHWARN', 40)), 300.0
SCRATCH_OWNER = {}
FLOOR = {k: int(v) for k, v in (x.split('=') for x in os.environ.get('G2048_Q_FLOOR', 'net=1,tech=1,speed=1').split(','))}   # cores a role can always take back
CLAIM_AFTER = float(os.environ.get('G2048_Q_CLAIM', 30))        # a job under its role's floor takes cores back after this wait (a GPU job at once)
LOAN_AFTER = float(os.environ.get('G2048_Q_LOAN', 300))         # a job whose role holds no core borrows cores after this wait
LOAN_SHORT, LOAN_SPAN = 300.0, 20.0   # cand73: a borrower predicted to end within LOAN_SHORT s may borrow from a job up to LOAN_SPAN of value above it
AGE = float(os.environ.get('G2048_Q_AGE', 120))                 # a job that waited this long for cores goes first
SHORT_LIMIT, SHORT_MAX, SHORT_CORES = float(os.environ.get('G2048_Q_SHORT', 45)), 2, 2
PEAK_STABLE, PEAK_MARGIN, PEAK_FRAC = float(os.environ.get('G2048_Q_PEAKSTABLE', 600)), 1.0, 0.2   # guard (1): a peak unchanged this long counts, plus 1 GB or 20% of it, whichever is smaller (14:15)
LOAD_FRAC = 0.6   # a stable peak counts as load-only when the last 10 to 20 minutes stayed under this share of it (06:20)
YOUNG_MIN, YOUNG_FRAC = 1.0, 0.5   # growth room of a job whose peak is young: max(1 GB, 50% of current), never past its cap (17:42)
LOW_MEM = float(os.environ.get('G2048_Q_LOWMEM', 4.0))   # guard (2)
HEAVY = 4.0                                               # guard (3): jobs above 4 GB declared are heavy
HEAVY_PER_KIND = int(os.environ.get('G2048_Q_HEAVYN', 2))  # 2026-11-22 20:30, the user lifted the count rule: two heavy CPU jobs and two heavy card jobs
HEAVY_MARGIN = float(os.environ.get('G2048_Q_HEAVYMARGIN', 3.0))   # beside another heavy job, declared memory must fit the real free RAM with this margin
UTIL_EVERY = float(os.environ.get('G2048_Q_UTIL', 60))
QUIET_LIMIT, QUIET_EVERY =float(os.environ.get('G2048_Q_QUIET', 120)), float(os.environ.get('G2048_Q_EVERY', 1200))
os.makedirs(Q + '/done', exist_ok=True)
# 2026-11-27 01:10 (the coordinator, cand68): each job leaves its exit status in runs/q/codes/ID, written by the bash that runs
# it, so a daemon that was restarted while the job ran reads the real code (at 00:52:21 speed_1126_212229 failed with exit 3
# after the 00:52:20 restart, was recorded "exit 0", and its qrun returned 0). No file: "exit code unknown", the job is failed
# with code None, and runs/q/done gets UNKNOWN_CODE. A signal death is re-raised by the bash, so a daemon that is still the
# parent sees -N as before. A job killed by its lane's timeout, by a stop of its scope, or by TERM to all its processes
# leaves no file (the bash dies with it); only a restarted daemon then reads "unknown"
os.makedirs(Q + '/codes', exist_ok=True)
UNKNOWN_CODE = 125
def code_path(j): return f"{Q}/codes/{j['id']}"
def code_read(j):
    """the exit code a job's bash wrote, or None (a code over 128 from a signal is read as -N, as Popen gives it)"""
    try: c = int(open(code_path(j)).read().strip())
    except (OSError, ValueError): return None
    return -(c - 128) if 128 < c < 160 else c
def code_clear(j):
    try: os.unlink(code_path(j))
    except OSError: pass
WAKE = Q + '/wake.fifo'


def wake_daemon():
    """tell the daemon that the queue changed (it then plans at once instead of at its next tick); harmless if no daemon listens"""
    try:
        fd = os.open(WAKE, os.O_WRONLY | os.O_NONBLOCK)   # fails at once when no daemon holds the other end
        try: os.write(fd, b'w')
        finally: os.close(fd)
    except OSError: pass


def mark_done(j, code):
    """a job added with --mark leaves its exit code in runs/q/done/NAME when it ends (runs/qrun.sh waits for that file)"""
    if not j.get('mark'): return True
    try:
        with open(f"{Q}/done/{j['name']}.tmp", 'w') as f: f.write(str(code))
        os.replace(f"{Q}/done/{j['name']}.tmp", f"{Q}/done/{j['name']}")
    except OSError as e:   # a full disk: the daemon tries again at its next plans (j['markcode'])
        j['markcode'] = code; print(f"{time.strftime('%m-%d %H:%M:%S')} the end of {j['name']} could not be written ({e}): tried again at the next plan", flush=True); return False
    j.pop('markcode', None); return True


class Lock:
    def __enter__(self):
        self.f = open(Q + '/lock', 'w'); fcntl.flock(self.f, fcntl.LOCK_EX); return self
    def __exit__(self, *a):
        self.f.close()


def load():
    try: return json.load(open(Q + '/jobs.json'))
    except FileNotFoundError: return []


def save(jobs):
    """the queue to disk, by a new file and a rename. A write that fails (a full disk) leaves the old file as it was and
    returns False: the caller keeps its state and tries again"""
    try:
        with open(Q + '/jobs.json.tmp', 'w') as f: json.dump(jobs, f, indent=1)
        os.replace(Q + '/jobs.json.tmp', Q + '/jobs.json')
    except OSError as e:
        print(f"{time.strftime('%m-%d %H:%M:%S')} the queue could not be written ({e}): the file on disk is the one of before", flush=True); return False
    return True


def merge_pending(disk, pending):
    """the daemon's own state after a save that failed, with what the clients have written to the file since: jobs added,
    queued jobs cancelled, a running job told to stop, a new declared memory or value"""
    mine = {x['id']: x for x in pending}
    for x in disk:
        p = mine.get(x['id'])
        if p is None: pending.append(x); continue
        if x['state'] == 'cancelled' and p['state'] == 'queued': p['state'] = 'cancelled'
        for k in ('code', 'note', 'ram', 'value'):
            if k in x and x.get(k) != p.get(k) and p['state'] in ('queued', 'running') and (k in ('ram', 'value') or x.get('note') == 'cancelled'): p[k] = x[k]
    return pending


class SafeOut:
    """the daemon's log: a line that cannot be written (a full disk) is dropped, it does not stop the daemon"""
    def __init__(self, f): self.f = f
    def write(self, s):
        try: return self.f.write(s)
        except OSError: return 0
    def flush(self):
        try: self.f.flush()
        except OSError: pass


def now(): return time.time()
def hms(s): s = int(s); return f'{s // 3600}:{s % 3600 // 60:02d}:{s % 60:02d}'
def mem_avail_gb():
    for l in open('/proc/meminfo'):
        if l.startswith('MemAvailable'): return int(l.split()[1]) / 1048576
def disk_free_gb(): s = os.statvfs(DISK); return s.f_bavail * s.f_frsize / 1e9
def sys_free_gb(): s = os.statvfs(SYS_DISK); return s.f_bavail * s.f_frsize / 1e9
def scratch_measure():
    """start a du of the scratch folders in the background (the daemon calls it; the result is read by scratch_sizes)"""
    tmp = Q + '/scratch.du.tmp'
    try: subprocess.Popen(['sh', '-c', f"timeout 120 du -x -B1 --max-depth=1 {SCRATCH} > {shlex.quote(tmp)} 2> /dev/null; mv {shlex.quote(tmp)} {shlex.quote(Q + '/scratch.du')}"], stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True)
    except OSError: pass
def scratch_sizes():
    """(GB by first-level directory of the scratch folders, largest first; '(files)' = the files beside the directories; age of the measure in seconds)"""
    try: lines = open(Q + '/scratch.du').read().splitlines(); age = now() - os.path.getmtime(Q + '/scratch.du')
    except OSError: return [], None
    roots = {}; sub = {}
    for l in lines:
        try: b, path = l.split('\t', 1); b = int(b)
        except ValueError: continue
        if os.path.basename(path) == 'scratchpad': roots[path] = b
        else: sub[path] = b
    sizes = {}
    for path, b in sub.items(): sizes[os.path.basename(path)] = sizes.get(os.path.basename(path), 0) + b
    files = sum(roots.values()) - sum(sub.values())
    if files > 0: sizes['(files)'] = files
    return sorted(((k, v / 1e9) for k, v in sizes.items()), key=lambda x: -x[1]), age
def scratch_text(n=4):
    sz, _ = scratch_sizes()
    return ', '.join(f"{k} {v:.0f} GB" + (f" ({SCRATCH_OWNER[k]})" if k in SCRATCH_OWNER else '') for k, v in sz[:n]) or 'not measured yet'
def gpu_free():
    if os.environ.get('G2048_Q_GPUFREE'): return int(os.environ['G2048_Q_GPUFREE']) - sum(_GPU.get('fake', {}).values())   # tests only
    try: return int(subprocess.run(['nvidia-smi', '--query-gpu=memory.free', '--format=csv,noheader,nounits'], capture_output=True, text=True, timeout=20).stdout.split()[0])
    except Exception: return 0
_GPU = {'t': 0.0, 'free': 0, 'procs': {}}
def gpu_now():
    """(MiB free on the card, MiB held by each process), read at most every 2 seconds"""
    if now() - _GPU['t'] > 2.0:
        _GPU['free'] = gpu_free(); procs = {}
        try:
            for l in subprocess.run(['nvidia-smi', '--query-compute-apps=pid,used_memory', '--format=csv,noheader,nounits'], capture_output=True, text=True, timeout=20).stdout.splitlines():
                f = [x.strip() for x in l.split(',')]
                if len(f) == 2 and f[0].isdigit() and f[1].isdigit(): procs[int(f[0])] = procs.get(int(f[0]), 0) + int(f[1])
        except Exception: pass
        _GPU['procs'] = procs; _GPU['t'] = now()
    return _GPU['free'], _GPU['procs']
def job_pids(job):
    try: return [int(x) for x in open(job['cgroup'] + '/cgroup.procs').read().split()]
    except (OSError, KeyError, TypeError, ValueError): return tree(job['pid']) if job.get('pid') else []
def gpu_held(job):
    """MiB of the GPU that the processes of a running job hold now"""
    _, procs = gpu_now(); return sum(procs.get(p, 0) for p in job_pids(job)) if procs else 0
# Shared card weights (2026-11-23, with the data agent: src/repr_gpushare.rs, runs/gpuw_server.sh). A job with --gshared KEY:MIB
# is a client of one server per KEY that holds the network on the card (MIB, f94 about 5800) in the user service
# g2048-gpuw-KEY.service, outside every job's scope. Its --gpu is its own MiB (about 600 at G2048_GPUCHUNK=131072). The
# server's MiB count once per KEY: in the need of a client while no server of KEY is up, then as promised until the
# server's processes hold them. Its host memory counts as GSRV_RAM (its MemoryMax). The planner starts the server before
# the first client and stops the servers it started once no client of KEY has run for GSRV_IDLE seconds.
GSRV = os.environ.get('G2048_Q_GSRV', ROOT + '/runs/gpuw_server.sh')
GSRV_RAM, GSRV_IDLE = 0.5, 60.0   # 0.5 since 2026-11-23 08:20: the data agent measured 182 MiB peak RSS, 42 MiB in the cgroup after the upload (MemoryMax 2G stays)
# a client counts at GSHARE_FULL MiB until it proves that it uses the server (the data agent, 06:55): a binary built before
# runs/data_gpushare_fastgpu.patch ignores G2048_GPUW and uploads its own 5632 MiB on top of the server
GSHARE_FULL, GSHARE_GRACE = 6800, 30.0   # 05:20: grace 30 s (was 90). A new client counts at 6800 MiB until it has held its
# own small share this long, and with 2 min re-read clients starting in turn each start blocked the card for 90 s (05:09 to
# 05:12, the card at 15 to 44%). A client that loads its own copy takes 4.9 s for the upload (data_1123_040254), so 30 s still
# catches it
def gclient_mib(x, jobs=None):
    """MiB of the card a running job is counted for: its declaration, or GSHARE_FULL for a shared-weight client that has
    not proven its share (held some card memory, at most twice its declaration, after GSHARE_GRACE s) or failed it"""
    if x.get('gshared') and not x.get('gshare_ok'):
        # 17:25: a client that has held no card memory at all after GSHARE_GRACE s is not loading a copy of the weights: it is
        # at its declaration. 17:21 sat3.sh (client 1 of a two-client barrier) held 0 MiB in its barrier wait and was counted
        # at 6800, so client 2 waited on "6800 promised" and the card read 0%. A copy shows up as held memory, and
        # gshare_check marks a client that holds more than twice its declaration.
        if not x.get('gshare_bad') and x['state'] == 'running' and now() - x.get('started', now()) >= GSHARE_GRACE and gpu_held(x) == 0: return x.get('gpu', 0)
        return max(x.get('gpu', 0), GSHARE_FULL)
    if x.get('gshared') and x['state'] == 'running':
        lg = glearn(x, jobs) if jobs is not None else None
        if lg is not None: return lg
    return x.get('gpu', 0)
def gshare_check(jobs):
    """the daemon, every plan: a --gshared client must hold card memory of its own size, not a copy of the weights"""
    for x in jobs:
        if x['state'] != 'running' or not x.get('gshared') or x.get('gshare_ok') or x.get('gshare_bad'): continue
        held = gpu_held(x)
        if held > 2 * x.get('gpu', 0):
            x['gshare_bad'] = True
            print(f"{time.strftime('%m-%d %H:%M:%S')} WARNING: {x['name']} declared --gshared {x['gshared'][0]} with {x['gpu']} MiB of its own but holds {held} MiB: it does not use the server (a binary built before runs/data_gpushare_fastgpu.patch?); counted at {max(GSHARE_FULL, held)} MiB from now on", flush=True)
        elif held > 0 and now() - x.get('started', now()) > GSHARE_GRACE: x['gshare_ok'] = True
_GS = {}
def gshared_opt(v):
    if not v: return None
    k, _, m = v.rpartition(':'); assert k and m.isdigit() and int(m) > 0, '--gshared KEY:MIB, for example f94:5800'
    return [k, int(m)]
def cardmib(x): return x.get('gpu', 0) + (x['gshared'][1] if x.get('gshared') else 0)
def gsrv(key):
    """dict(up, pids, mem GB) of the server of KEY, read at most every 2 seconds"""
    c = _GS.get(key)
    if c and now() - c['t'] < 2.0: return c
    unit = f"g2048-gpuw-{key}.service"; up, pids, mem = False, [], 0.0
    try:
        r = dict(l.split('=', 1) for l in subprocess.run(['systemctl', '--user', 'show', unit, '-p', 'ActiveState', '-p', 'ControlGroup'], capture_output=True, text=True, timeout=10).stdout.splitlines() if '=' in l)
        up = r.get('ActiveState') in ('active', 'activating', 'deactivating')
        if up and r.get('ControlGroup'):
            cg = '/sys/fs/cgroup' + r['ControlGroup']
            pids = [int(v) for v in open(cg + '/cgroup.procs').read().split()]
            mem = int(open(cg + '/memory.current').read()) / 2**30
    except Exception: pass
    c = _GS[key] = dict(t=now(), up=up, pids=pids, mem=mem); return c
def gsrv_mine():
    try: return json.load(open(Q + '/gsrv.json'))
    except (OSError, ValueError): return {}
def gsrv_save(d):
    try:
        with open(Q + '/gsrv.json.tmp', 'w') as f: json.dump(d, f)
        os.replace(Q + '/gsrv.json.tmp', Q + '/gsrv.json')
    except OSError: pass
def gkeys(jobs):
    """{KEY: server MiB} of the keys whose server is up or has a running client"""
    k = {}
    for x in jobs:
        if x.get('gshared') and x['state'] == 'running': k[x['gshared'][0]] = max(k.get(x['gshared'][0], 0), x['gshared'][1])
    for key, v in gsrv_mine().items():
        if key not in k and gsrv(key)['up']: k[key] = v.get('mib', 0)
    return k
def gsrv_held(key):
    _, procs = gpu_now(); return sum(procs.get(p, 0) for p in gsrv(key)['pids']) if procs else 0
CLIENT_SETTLE = 300.0   # a shared client older than this is counted at its peak held MiB in gpu_plan_free (18:15)
CLIENT_MARGIN = 100   # 13:30: a client that joins a running server needs its own MiB plus 100. Clients hold 422 to 566 MiB of a 600
# declaration, and with the 300 margin a third client (needs 900) did not fit in 758 MiB of plan room that held it easily
# 2026-11-24 02:25: a client of a running server needs its learned card size when the same command (mem_key) of the same
# server held card memory GLEARN_N times or more after its share was proven, all ending with code 0 or still running settled.
# The figure is GLEARN_F x the largest of them, never more than the declaration. Seen 01:25 to 01:37 and 01:56 to 02:00:
# re-read clients declared 600 and held 422 to 470 (14 of 14), the server held 5726 of the 7776 MiB, and a fourth client
# needed 700 free while 640 to 680 were free, so the card ran three clients at 34 to 56% for 16 min (four run at 85 to 94%).
# 03:15 (the coordinator): learned per command key AND card shape, from the first runs. The shape is the player's FLIGHT (the
# FLIGHT= line of PLAYER_CONF or runs/player.conf, read when the client starts), PLAYER_FLIGHT and G2048_GPUCHUNK: a FLIGHT
# 1024 client held up to 584 MiB where a FLIGHT 256 one held 470, and runs/player.conf changes in place, so the mem_key alone
# would learn the old size. Runs without a stored shape do not count. GLEARN_N 2. The learned figure may now be above the
# declaration as well as below it (a client seen at 882 MiB that declared 600 is counted at 971 MiB).
GLEARN_N, GLEARN_F = 1, 1.10   # 03:35 (the coordinator): from the first settled run of the SAME CARD SHAPE, any command of
# the server (tech_1124_021303 at --gpuflight 1024 held 470, so the next client needs 517 + 100). The largest sample of the
# shape counts, so a client that grows past it raises the figure for the next ones. A failure of the job's own command
# still turns learning off for that command
def gshape(j):
    import re
    env = j.get('env') or {}
    conf = env.get('PLAYER_CONF') or 'runs/player.conf'
    if not conf.startswith('/'): conf = os.path.join(ROOT, conf)
    fl = '?'; pi = 'auto'; lv = '0'; bn = '?'
    try:
        for l in open(conf):
            if l.lstrip().startswith('#'): continue
            m = re.match(r'\s*FLIGHT=(\S*)', l)
            if m: fl = m.group(1)
            m = re.match(r'\s*BIN=(\S+)', l)
            if m: bn = os.path.basename(m.group(1))
            m = re.search(r'\bG2048_PIPE=(\S+)', l)
            if m: pi = m.group(1)
            m = re.search(r'\bG2048_LEV=(\S+)', l)
            if m: lv = m.group(1)
    except OSError: pass
    # 06:14: the pipe depth is part of the shape (G2048_PIPE=6 went live in runs/player.conf about 06:15; more game groups in flight)
    # 18:45: and the depth-2 card path (G2048_LEV): a v25 client at 984 held up to 1956 MiB, one at 0 about 470
    lv = env.get('G2048_LEV', lv); lv = '984' if lv.startswith('${') else lv
    sh = f"F{fl}|P{env.get('PLAYER_FLIGHT', '1')}|C{env.get('G2048_GPUCHUNK', '131072')}|Q{env.get('G2048_PIPE', pi)}"
    sh = sh if lv in ('', '0') else sh + f"|L{lv}"
    # 2026-11-27 (cand70): the binary is part of the shape. Seen 16:28: two luck_v43b runs of the morning held 1,950 MiB (its
    # hash cliff) under the shape of every stack5 client, so a young luck_v43d client (bounded at about 930 MiB, holding 678)
    # counted at 2,146 MiB for its first 5 minutes and the second client waited on 1,468 MiB "promised". A queued job's
    # binary is PLAYER_BIN in its env, else the BIN= line of its conf; a script that sets its own is read from the process
    # (gflight_seen) once it holds the card. '?' matches nothing.
    return sh + f"|B{os.path.basename(env['PLAYER_BIN']) if env.get('PLAYER_BIN') else bn}"
SHAPE_ORDER = 'FPCQLB'
def shape_norm(parts):
    """one spelling of a card shape: its parts by letter, in SHAPE_ORDER (the stored shapes of before cand70 had Q before L,
    and oshape moved Q behind L, so a queued job never matched the samples of an L shape)"""
    d = {}
    for q in parts:
        if q: d[q[0]] = q
    return '|'.join(d[k] for k in SHAPE_ORDER if k in d) + ''.join('|' + d[k] for k in sorted(d) if k not in SHAPE_ORDER)
def gflight_seen(x, procs):
    """03:30: the --gpuflight of the client process that holds the card, read once from /proc (a script may pass its own
    conf, so the FLIGHT= of PLAYER_CONF can be wrong: seen 03:26, two clients labelled F1024 ran --gpuflight 256)"""
    for p in job_pids(x):
        if not procs.get(p): continue
        try: a = open(f'/proc/{p}/cmdline').read().split('\0')
        except OSError: continue
        x['gflight'] = a[a.index('--gpuflight') + 1] if '--gpuflight' in a and a.index('--gpuflight') + 1 < len(a) else 'none'
        if a and a[0]: x['gbin'] = os.path.basename(a[0])   # cand70: the binary that holds the card
        try:
            e = dict(v.split('=', 1) for v in open(f'/proc/{p}/environ').read().split('\0') if '=' in v)
            x['gpipe'] = e.get('G2048_PIPE', 'auto')
        except OSError: pass
        return
def oshape(x):
    """the card shape a run had: the stored gshape with the flight seen on its process when there is one"""
    sh = x.get('gshape')
    if not sh: return sh
    parts = [q for q in sh.split('|') if not q.startswith('B')]
    if 'gflight' in x: parts = [q for q in parts if not q.startswith('F')] + ['F' + str(x['gflight'])]
    if 'gpipe' in x: parts = [q for q in parts if not q.startswith('Q')] + ['Q' + str(x['gpipe'])]
    # cand70: the binary seen on the process; a run that never showed one (every run before cand70) carries 'B-', which no
    # job's shape has, so the old samples (v43b's 1,950 MiB among them) teach nothing
    return shape_norm(parts + ['B' + str(x['gbin']) if 'gbin' in x else 'B-'])
def glearn(j, jobs):
    g = j.get('gshared')
    if not g: return None
    k = mem_key(j); pk = []; own = 0
    # cand70: a job that has not shown its binary yet (queued, or running before it holds the card) is its declared shape
    sh = oshape(j) if j.get('gshape') and 'gbin' in j else shape_norm((j.get('gshape') or gshape(j)).split('|'))
    if sh.endswith('|B?') or '|B' not in sh: return None
    for x in jobs:
        if x is j or (x.get('gshared') or [None])[0] != g[0]: continue
        if mem_key(x) == k and x['state'] in ('done', 'failed') and x.get('code') not in (0, -15, -2, None): return None   # a failure of this command: no learning
        if not x.get('gshare_ok') or not x.get('gpu_real') or oshape(x) != sh: continue
        if x['state'] == 'done' and x.get('code') in (0, -15): pk.append(x['gpu_real']); own += mem_key(x) == k
        elif x['state'] == 'running' and now() - x.get('started', now()) >= CLIENT_SETTLE: pk.append(x['gpu_real']); own += mem_key(x) == k
    if len(pk) < GLEARN_N: return None
    lg = int(GLEARN_F * max(pk)) + 1
    # samples of other commands only lower a usual client declaration (up to 1.3 x the figure): a job that declares far more
    # (gprof_alone, 2100) may set its own chunk in its script, which the shape cannot see
    if not own and j.get('gpu', 0) > 1.3 * lg: return None
    return lg
def gpu_need(j, jobs):
    """MiB of the card job j needs: its own, plus its server's when no server of its KEY is up or counted"""
    g = j.get('gshared')
    if g and g[0] in gkeys(jobs):   # joins a running server: margin CLIENT_MARGIN, not GPU_MARGIN
        lg = glearn(j, jobs)
        # 03:35: a learned size carries its own margin (GLEARN_F), so no CLIENT_MARGIN on top: the card reports 616 free beside
        # three 470 MiB clients, and 517 + 100 did not fit
        # 2026-11-27 (cand70, the coordinator: luck_v43d is bounded at about 930 MiB a client and its clients declare 930): a
        # learned size raises a queued client's need and never lowers it under its declaration plus CLIENT_MARGIN. The
        # declaration is the bound the binary can reach; the learned size is 1.10 x the largest peak seen so far, 641 MiB
        # after two clients at 582, and a third then started beside them (3 x 700 MiB of the 2,037). The lowering of 11-24
        # had not acted on any L984 conf since 11-24 18:45 (the shape spelling), so nothing that ran since changes
        return max(j.get('gpu', 0) - (GPU_MARGIN - CLIENT_MARGIN), (lg or 0) - GPU_MARGIN)
    return j.get('gpu', 0) + (g[1] if g else 0)
def gpu_plan_free(jobs):
    """MiB of the GPU a new job can count on: what the card reports free, less what the running jobs declared (or were
    seen to hold) and have not taken yet, and less what the shared-weight servers will hold and do not hold yet"""
    free, _ = gpu_now(); promised = 0
    for x in jobs:
        if x['state'] == 'running' and (x.get('gpu') or x.get('gpu_real')):
            # 2026-11-23 18:15 (the networks agent): a proven shared client up CLIENT_SETTLE s or more is counted at the most it was
            # seen to hold, not at its declaration. Clients declared 600 and held 422 to 470 for 1.5 h, and the 130 to 178 MiB
            # gap of each stayed "promised" for good.
            settled = x.get('gshared') and x.get('gshare_ok') and x.get('gpu_real') and now() - x.get('started', now()) >= CLIENT_SETTLE
            # 2026-11-27 (cand70, the coordinator: the right count of 930 MiB clients): a settled client counts at the larger of
            # its own peak and the learned size of its shape and binary. Its peak so far is not its size: luck_v43d clients
            # read 582 to 702 MiB over a seed, and two at 584 and 678 left room for a third at the learned 773, 3 x 700 of 2,037
            promised += max((max(x['gpu_real'], glearn(x, jobs) or 0) if settled else max(gclient_mib(x, jobs), x.get('gpu_real', 0))) - gpu_held(x), 0)
    for key, mib in gkeys(jobs).items():
        h = gsrv_held(key)
        # 03:30: a server that holds its weights (within 200 MiB of its declaration) has taken all it will take. f94 declared
        # 5800 and held 5726 for 11 h, and the 74 MiB stayed promised, so a fourth client (618 MiB) saw 566 free of 640.
        if h < mib - 200: promised += max(mib - h, 0)
    return free - promised
CARD_YOUNG, CARD_LOW1 = 60.0, 60.0   # 05:15: the share gate's measuring window after a client start, and the 1 min card % that skips it
CARD_THIRD = 85.0   # a third client of one server starts only while two keep the card under this % (the coordinator, 2026-11-23 08:20)
_CU = []
def _cu_seed():
    """2026-11-24 01:20: a reload or restart empties _CU, and the third-client gate then waits 120 s of new samples (seen
    01:19, the card at 32% with two clients while the gate read 'measuring'). Seed it from the last 10 minutes of util.jsonl
    (one sample a minute)."""
    try:
        t = time.time(); rows = []
        with open(Q + '/util.jsonl', 'rb') as f:
            f.seek(0, 2); f.seek(max(0, f.tell() - 200000)); lines = f.read().decode(errors='ignore').splitlines()[1:]
        for l in lines:
            try: r = json.loads(l)
            except ValueError: continue
            if r.get('gpu_util') is not None and t - r['t'] <= 600: rows.append((float(r['t']), float(r['gpu_util'])))
        _CU.extend(sorted(rows))
    except OSError: pass
_cu_seed()
def card_util(span=600.0):
    """(mean card use % over the last SPAN seconds, seconds covered); one nvidia-smi sample at most every 2 s"""
    t = now()
    if not _CU or t - _CU[-1][0] > 2.0:
        try: _CU.append((t, float(subprocess.run(['nvidia-smi', '--query-gpu=utilization.gpu', '--format=csv,noheader,nounits'], capture_output=True, text=True, timeout=20).stdout.split()[0])))
        except Exception: pass
    del _CU[:max(0, len(_CU) - 400)]
    w = [u for ts, u in _CU if t - ts <= span]
    return (sum(w) / len(w) if w else 0.0), (t - min(ts for ts, _ in _CU if t - ts <= span) if w else 0.0)
def card_empty_free(jobs):
    """MiB the card would have free with no job and no shared-weight server on it"""
    free, _ = gpu_now()
    return free + sum(gpu_held(x) for x in jobs if x['state'] == 'running') + sum(gsrv_held(k) for k in gsrv_mine())
def card_free_for(H, jobs):
    """2026-11-24 01:10 (the coordinator, 01:13 message): MiB the card would have free for H once every running job of LOWER value
    has left. Jobs of H's value or more stay. A shared-weight server stays while any staying client maps it, and always
    when H is one of its own clients (seen 01:13: speed_1124_011020 needed 1600 + 300 MiB as a client of f94; the card with
    the f94 server resident frees 1,360 at most, and the drain for it held every card job at 0%)."""
    # 01:19: from the planned free memory (promises to young jobs held back), not the raw free: seen 01:18, ct6b held 13
    # card jobs at 36% for 1550 MiB against 1566 free, 74 of them promised to a client still growing to its size
    free = gpu_plan_free(jobs); run = [x for x in jobs if x['state'] == 'running']
    stay = [x for x in run if eff_value(x) >= eff_value(H)]
    f = free + sum(gpu_held(x) for x in run if x not in stay)
    for k in gsrv_mine():
        if (H.get('gshared') or [None])[0] == k or any((x.get('gshared') or [None])[0] == k for x in stay): continue
        f += gsrv_held(k)
    return f
# a hold or drain for H that keeps the card under DRAIN_LOW % for DRAIN_LOW_S seconds in all is dropped for DRAIN_OFF s
DRAIN_LOW, DRAIN_LOW_S, DRAIN_OFF = 85.0, 600.0, 7200.0   # 03:15, the coordinator's rule: a hold never keeps the card under 85%
# for more than 10 min in all (counted from the hold's start, no restart when clients end; the 02:30 and 02:58 progress rule is
# gone). A job that needs a drain should run in fewer clients instead (runs/qrun.sh rule 6c)   # 02:12: was 30% for 15 min. Seen 01:41 to 01:53: a hold for ct6b
# (value 57, a client of 1450 MiB) kept 11 clients of value 55 off a card at 12 to 65% for 12 min, and the 30% count never
# reached its limit. The standing goal is the card above 85%: a hold that keeps it under 85% for 10 min is dropped
def hold_ok(H):
    if H.get('hold_off') and H.get('hold_off_v') != 3: H.pop('hold_off'); H.pop('lowcard_s', None)   # 02:30 and 02:58: holds dropped by an older rule (30% for 15 min, then 85% for 10 min) get their hold back
    return now() >= H.get('hold_off', 0)
def drain_watch(jobs):
    """the daemon, every plan: count the seconds a card hold or drain keeps the card under DRAIN_LOW %; past DRAIN_LOW_S, stop it"""
    t = now(); dt = min(30.0, t - _DW.get('t', t)); _DW['t'] = t
    held = {(x.get('wait') or '')[len('card held: '):].split(' ')[0] for x in jobs if x['state'] == 'queued' and (x.get('wait') or '').startswith('card held: ')}
    held |= {x['drain'].get('for') for x in jobs if x['state'] == 'running' and x.get('drain') and x['drain'].get('for')}
    if not held: return
    u, cov = card_util(60.0)
    for H in jobs:
        if H['state'] != 'queued' or H['name'] not in held: continue
        if cov >= 30 and u < DRAIN_LOW: H['lowcard_s'] = H.get('lowcard_s', 0.0) + dt
        if H.get('lowcard_s', 0.0) >= DRAIN_LOW_S and hold_ok(H):
            H['hold_off'] = t + DRAIN_OFF; H['lowcard_s'] = 0.0; H['hold_off_v'] = 3; H.pop('dw_free', None)
            print(f"{time.strftime('%m-%d %H:%M:%S')} card hold for {H['name']} dropped: it kept the card under {DRAIN_LOW:.0f}% for {DRAIN_LOW_S / 60:.0f} min without starting; no hold or drain for it for {DRAIN_OFF / 3600:.0f} h", flush=True)
_DW = {}
def card_hold(j, jobs):
    """a card reservation (2026-11-23 10:35, the architecture agent's MPS trial): while a queued card job H of higher value
    waits for room on the card, and H would fit the empty card, a card job of lower value does not start, so the card drains
    for H. Not for fillers as H. Memory waits of H do not hold the card (the card is not what H waits for then)."""
    if cardmib(j) < CARD_MIN_GPU: return None
    names = {x['name']: x for x in jobs}
    for H in jobs:
        if H is j or H['state'] != 'queued' or H.get('filler') or cardmib(H) < CARD_MIN_GPU or eff_value(H) <= eff_value(j): continue
        # only a job that waits for room on the card (13:20: data_1123_125426, held by the share gate, held the third client back),
        # or an --oldbin card job, which can never run beside the shared server (14:15: the g1h arm waited on memory beside clients)
        if not ((H.get('wait') or '').startswith('GPU:') or (H.get('oldbin') and not H.get('gshared'))) or card_share_gate(H, jobs) or not all(names.get(d, {}).get('state') == 'done' for d in H['after']): continue
        if (H.get('wait') or '').startswith(f"card held: {j['name']} "): continue   # no wait cycle
        if hold_ok(H) and gpu_need(H, jobs) + GPU_MARGIN <= card_free_for(H, jobs):
            return f"card held: {H['name']} (value {H['value']:.0f}) waits for {gpu_need(H, jobs)} MiB of the card, so lower-value card jobs wait while the card drains"
    return None
def card_drain(jobs):
    """the daemon, every plan (2026-11-23 14:15, the coordinator): while an --oldbin card job H of higher value waits and would
    fit the empty card, every running shared client of lower value is stopped at its next segment end and goes back to the
    queue (its slot restarts later with its full length). Segment end: a new luck process has started in the job since the
    drain began (the last segment's files are written by then), or none has run for 30 s. card_hold keeps new clients off."""
    names = {x['name']: x for x in jobs}
    hs = [H for H in jobs if H['state'] == 'queued' and H.get('oldbin') and not H.get('gshared') and not H.get('filler') and cardmib(H) >= CARD_MIN_GPU
          and all(names.get(d, {}).get('state') == 'done' for d in H['after']) and hold_ok(H) and gpu_need(H, jobs) + GPU_MARGIN <= card_free_for(H, jobs)]
    H = max(hs, key=lambda x: x['value'], default=None)
    for x in jobs:
        if x['state'] != 'running' or not x.get('gshared') or x.get('requeue'):
            continue
        if H is None or eff_value(x) >= eff_value(H):
            x.pop('drain', None); continue
        lp = []
        for p in job_pids(x):
            try:
                if 'luck' in open(f'/proc/{p}/comm').read(): lp.append(p)
            except OSError: pass
        d = x.get('drain')
        if not d:
            x['drain'] = dict(t=now(), pids=sorted(lp), seen=now() if lp else 0, **{'for': H['name']})
            print(f"{time.strftime('%m-%d %H:%M:%S')} card drain: {x['name']} (value {x['value']:.0f}) stops at its next segment end for {H['name']} (value {H['value']:.0f}, --oldbin)", flush=True)
            continue
        if lp: d['seen'] = now()
        new = bool(set(lp) - set(d['pids']))
        if new or (not lp and now() - max(d.get('seen', 0), d['t']) > 30):
            x['requeue'] = True
            subprocess.run(['systemctl', '--user', 'stop', '--no-block', x['unit'] + '.scope'], capture_output=True, timeout=30)
            print(f"{time.strftime('%m-%d %H:%M:%S')} card drain: {x['name']} stopped at a segment end ({'a new segment had started' if new else 'no game process for 30 s'}) and goes back to the queue", flush=True)
def card_share_gate(j, jobs):
    """the coordinator's calls of 2026-11-23 08:20. (1) Every card job goes through the shared server: a card job without
    --gshared waits while shared clients run, unless it is a frozen arm on an older binary (--oldbin). (2) A third client of
    one server starts only while the two that run keep the card under CARD_THIRD % (mean of up to 10 minutes, at least 2, both up 3 minutes;
    10 since 10:15, the coordinator: two clients averaged 65% while 13 to 17% of samples read above 85%)."""
    if cardmib(j) < CARD_MIN_GPU: return None
    cl = [x for x in jobs if x['state'] == 'running' and x.get('gshared') and not x.get('requeue')]
    if not j.get('gshared'):
        if cl and not j.get('oldbin'): return f"card: {len(cl)} shared-weight clients run; a card job without --gshared waits (every card job goes through the shared server; --oldbin for a frozen arm on an older binary)"
        # 13:15: also while shared clients are queued. Seen 13:03: net_1123_081628 (plain, 6800 MiB) took the whole card while four
        # clients waited on memory, and the card ran at 32% with no room for the server
        names = {x['name']: x for x in jobs}
        qc = [x for x in jobs if x['state'] == 'queued' and x.get('gshared') and all(names.get(d, {}).get('state') == 'done' for d in x['after'])]
        if qc and not j.get('oldbin'): return f"card: {len(qc)} shared-weight clients are queued; a card job without --gshared waits (every card job goes through the shared server; --oldbin for a frozen arm on an older binary)"
        return None
    # 2026-11-24 01:13, card fillers (runs/sched/basegen.sh): a filler client starts only while no normal card job is ready to
    # run and the card is under CARD_THIRD %; normal clients do not count filler clients at the gate (the plan stops a filler
    # client, which yields, when a normal client starts on a card above CARD_THIRD %)
    if j.get('filler'):
        # (normal card jobs sort ahead of fillers in every plan, so one that can start takes the card first; a job that
        # can never fit, or waits on the gate, does not hold the filler back)
        if lev_on(j) and len(cl) >= CARD_CAP_V25:
            w = next((x for x in jobs if x['state'] == 'queued' and not x.get('filler') and not x.get('gpu') and (x.get('wait') or '').startswith('cores')), None)
            if w: return f"card cap: {len(cl)} card clients run under v25 (two fill the card) and {w['name']} waits for cores"
        if cl:
            u, cov = card_util()
            if cov < 120 or u >= CARD_THIRD: return f"card filler: the card is at {u:.0f}% (mean of {cov / 60:.0f} min), a filler client starts only under {CARD_THIRD:.0f}%"
        return None
    same = [x for x in cl if x['gshared'][0] == j['gshared'][0] and not x.get('filler')]
    # 02:45: a job of higher value than every running client of its server is not held by the gate. It then waits for card
    # memory, and card_hold drains the lower-value clients for it. Seen 02:43: ct6b (value 57) got its hold back, then the
    # gate read 88% with three value-55 clients, and the hold, which skips a job the gate holds, let them refill the card.
    if same and hold_ok(j) and all(eff_value(j) > eff_value(x) for x in same) and gpu_need(j, jobs) + GPU_MARGIN <= card_free_for(j, jobs): return None
    if len(same) >= 2:
        u, cov = card_util()
        # 05:15 (the coordinator): the measuring window after a client start is 60 s (was 180), and a card under CARD_LOW1 % over
        # the last minute skips it. Seen 05:09 to 05:12: re-read clients of 2 min ended and started in turn, each start reset the
        # 180 s window, and the card read 15 to 44% with three clients while four waited
        u1, c1 = card_util(60.0)
        if not (c1 >= 30 and u1 < CARD_LOW1) and (cov < 120 or any(now() - x.get('started', now()) < CARD_YOUNG for x in same)): return f"card: {len(same)} shared clients run; a third starts only under {CARD_THIRD:.0f}% card use (measuring)"
        if u >= CARD_THIRD: return f"card: {len(same)} shared clients keep the card at {u:.0f}% (mean of the last {cov / 60:.0f} min, up to 10), a third starts only under {CARD_THIRD:.0f}%"
    return None
def gsrv_start(j):
    """before the first client of KEY: start its server (returns at once) and give the client the handle path"""
    key = j['gshared'][0]
    j['env'].setdefault('G2048_GPUW', f"/dev/shm/g2048-gpuw/{key}.h"); j['env'].setdefault('G2048_GPUCHUNK', '131072'); j['env'].setdefault('G2048_GPUWAIT', '300')
    if gsrv(key)['up']: return
    try: r = subprocess.run([GSRV, 'start', key], cwd=ROOT, capture_output=True, text=True, timeout=30)
    except Exception as e: print(f"{time.strftime('%m-%d %H:%M:%S')} WARNING: {GSRV} start {key} failed: {e}", flush=True); return
    _GS.pop(key, None)
    if r.returncode != 0:
        print(f"{time.strftime('%m-%d %H:%M:%S')} WARNING: {GSRV} start {key} exit {r.returncode}: {(r.stderr or r.stdout).strip()[:200]}; {j['name']} starts and waits for the handle itself", flush=True); return
    d = gsrv_mine(); d[key] = dict(t=now(), mib=j['gshared'][1]); gsrv_save(d)
    print(f"{time.strftime('%m-%d %H:%M:%S')} shared weights: server {key} started for {j['name']} ({j['gshared'][1]} MiB of the card, {GSRV_RAM:.0f} GB of RAM)", flush=True)
def gsrv_reap(jobs):
    """the daemon, every plan: stop a server it started once no client of its KEY has run for GSRV_IDLE seconds"""
    d = gsrv_mine(); ch = False
    for key, v in list(d.items()):
        cl = [x for x in jobs if (x.get('gshared') or [None])[0] == key]
        # 2026-11-24 00:20: a newer server binary takes over at the next natural gap (no forced drain); say so once
        try: bt = os.path.getmtime(os.environ.get('GPUW_BIN', ROOT + '/target/release/repr_gpushare'))
        except OSError: bt = 0
        if bt > v.get('t', 0) and not v.get('newer_said'):
            v['newer_said'] = True; ch = True
            print(f"{time.strftime('%m-%d %H:%M:%S')} shared weights: the server binary of {key} is newer than the running server; it takes over when no client of {key} has run for {GSRV_IDLE:.0f} s", flush=True)
        if any(x['state'] == 'running' for x in cl): continue
        last = max([x.get('ended', 0) for x in cl] + [x.get('yhold', (0, 0))[1] for x in cl] + [v.get('t', 0)])   # 13:12: a client stopped for a waiter counts as just ended (the server stopped at once and its restart cost the card)
        if now() - last < GSRV_IDLE: continue
        if gsrv(key)['up']:
            subprocess.Popen([GSRV, 'stop', key], cwd=ROOT, stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True)
            print(f"{time.strftime('%m-%d %H:%M:%S')} shared weights: server {key} stopped, no client for {(now() - last):.0f} s", flush=True)
        del d[key]; ch = True; _GS.pop(key, None)
    if ch: gsrv_save(d)
GPU_RECENT = 1800.0   # a GPU job of another role that ended this recently is expected to have a successor
SHARE_GRACE, PROMISE_WINDOW = 60.0, 120.0
def share_of(x):
    """the share of job x as counted: [KEY, GB], or None when it has none or it was not proven"""
    return None if x.get('share_bad') else x.get('shared')
def promised_gb(jobs):
    """GB that jobs started in the last PROMISE_WINDOW seconds declared as private memory and do not hold yet"""
    t = now(); tot = 0.0
    for x in jobs:
        if x['state'] != 'running' or x.get('requeue') or t - x.get('started', 0) > PROMISE_WINDOW: continue
        k = x.get('shared') if x.get('share_ok') else None; tot += max(0.0, x['ram'] - (k[1] if k else 0.0) - x.get('mem', 0.0))
    return tot
def rss_file_gb(job):
    tot = 0
    for p in job_pids(job):
        try:
            for l in open(f'/proc/{p}/status'):
                if l.startswith('RssFile:'): tot += int(l.split()[1]); break
        except OSError: pass
    return tot / 2**20
SHARED_DIR = '/mnt/steamlibrary/g2048math/shared/'
def maps_shared(job, key):
    """True when a process of the job maps a file of SHARED_DIR whose name holds KEY (2026-11-23, the networks agent: a card
    job on --gpuflight keeps the weights on the card, so its RssFile stays near 100 MB while it maps the shared copy)"""
    for p in job_pids(job):
        try:
            for l in open(f'/proc/{p}/maps'):
                i = l.find(SHARED_DIR)
                if i >= 0 and key in l[i + len(SHARED_DIR):]: return True
        except OSError: pass
    return False
def share_check(jobs):
    """the daemon, every plan: a job that declared --shared must map the shared copy within SHARE_GRACE seconds. Proof:
    RssFile of 1 GB or more, or a mapping of the shared copy (maps_shared). A job marked bad that maps it later is cleared."""
    for x in jobs:
        if x['state'] != 'running' or not x.get('shared') or x.get('share_ok'): continue
        if x.get('share_bad'):
            if maps_shared(x, x['shared'][0]):
                x['share_bad'] = None; x['share_ok'] = True
                print(f"{time.strftime('%m-%d %H:%M:%S')} share: {x['name']} maps the shared {x['shared'][0]} copy; its share counts again", flush=True)
            continue
        if rss_file_gb(x) >= 1.0 or maps_shared(x, x['shared'][0]): x['share_ok'] = True; continue
        if now() - x.get('started', now()) > SHARE_GRACE:
            x['share_bad'] = True
            print(f"{time.strftime('%m-%d %H:%M:%S')} WARNING: {x['name']} declared --shared {x['shared'][0]}:{x['shared'][1]:.0f} but maps no shared network after {SHARE_GRACE:.0f} s (a program built before runs/speed_apply_sharednet.py, or G2048_NETSHARE=0): its full {x['ram']:.0f} GB are counted from now on", flush=True)
def charge(x):
    """GB of the budget a running job counts for: its measured peak plus PEAK_MARGIN once the peak has not grown for
    PEAK_STABLE seconds, else its declaration; never more than the declaration (its cap). Guard (1) at the top."""
    if x['state'] == 'running' and x.get('filler') and x.get('mem', 0) > 0: return min(x['ram'], x['mem'])   # 17:05: a filler at its present memory (the low-memory guard freezes fillers under 4 GB)
    if x['state'] == 'running' and x.get('peak_t') and now() - x['peak_t'] > PEAK_STABLE and x.get('peak', 0) > 0:
        p = max(x.get('peak', 0.0), x.get('mem', 0.0)); return min(x['ram'], p + min(PEAK_MARGIN, PEAK_FRAC * p))
    return x['ram']
def budget_used(jobs, extra=None):
    """GB of the memory budget taken by the running jobs (and job `extra`, or a list of jobs): a KEY of --shared counts once"""
    tot, sh = 0.0, {}
    ex = extra if isinstance(extra, list) else [extra] if extra else []
    for x in [x for x in jobs if x['state'] == 'running' and not x.get('requeue')] + ex:
        k = share_of(x)
        if k: tot += min(x['ram'] - k[1], charge(x)); sh[k[0]] = max(sh.get(k[0], 0.0), k[1])   # the peak may hold the share too: counted in full
        else: tot += charge(x)
    return tot + sum(sh.values())
def shared_held(jobs):
    """GB of the shared networks that running jobs hold, by KEY (a share counts once it is proven: see share_check)"""
    sh = {}
    for x in jobs:
        k = x.get('shared') if x.get('share_ok') else None
        if x['state'] == 'running' and k: sh[k[0]] = max(sh.get(k[0], 0.0), k[1])
    return sh
def mem_need(j, jobs):
    """(GB that job j needs available, GB available counted without the shared networks held)"""
    sh = shared_held(jobs); k = j.get('shared')
    return j['ram'] - (min(k[1], sh[k[0]]) if k and k[0] in sh else 0.0), mem_avail_gb() - sum(sh.values()) - promised_gb(jobs)
def mem_why(j, jobs):
    need, av = mem_need(j, jobs)
    return f"memory: {av:.1f} GB available" + (" (less the shared networks held and the memory promised to jobs just started)" if shared_held(jobs) or promised_gb(jobs) else '') + f", needs {need:.0f} + {RESERVE:.0f}" if av < need + RESERVE else None
def growth_room(x):
    """GB a running non-filler job may still take. Once its peak has not grown for PEAK_STABLE seconds: up to that peak.
    While the peak is young: min(cap - current, max(YOUNG_MIN GB, YOUNG_FRAC of current)) (the coordinator, 17:42).
    The LOW_MEM reserve and the freeze of fillers under LOW_MEM available stay the real safety."""
    if 'rmem' in x: cur, pk, pt = x['rmem'], x.get('rpeak', 0.0), x.get('rpeak_t')   # 09:00: real memory, the read cache left out
    else: cur, pk, pt = x.get('mem', 0.0), x.get('peak', 0.0), x.get('peak_t')
    if pt and now() - pt > PEAK_STABLE and pk > 0:
        # 2026-11-22 06:20 (networks agent: a card player peaks at 7.0 GB at load, then runs at 1.5 GB): a peak that the job
        # has stayed far below for a full bucket was a load peak. Then the room is the young formula on its recent memory.
        rec = max(x.get('wmax0', -1.0), x.get('wmax', 0.0))
        # only card players (the networks agent, 06:17: tdtrace fits peak again at every write pass)
        if 'wmax0' in x and rec < LOAD_FRAC * pk and cardmib(x) >= CARD_MIN_GPU:
            return max(0.0, min(x['ram'], pk, rec + max(YOUNG_MIN, YOUNG_FRAC * rec)) - cur)
        return max(0.0, min(x['ram'], pk) - cur)
    r = max(0.0, min(x['ram'] - cur, max(YOUNG_MIN, YOUNG_FRAC * cur)))
    if warm_job(x): r = max(r, min(x['ram'] - cur, WARM_FRAC * x['ram'] - cur))   # cand78
    return r
WARM_S, WARM_FRAC = 600.0, 0.7
def warm_job(x):
    """cand78: a plain job above HEAVY GB declared in its first WARM_S seconds: its room is at least WARM_FRAC of its declaration less its memory now"""
    return bool(x['ram'] > HEAVY and not x.get('gshared') and not x.get('shared') and not x.get('filler') and now() - x.get('started', now()) < WARM_S)
# 2026-11-23 23:15 (the coordinator: card clients declare 8 GB, run at 2.5 to 3.7 GB real, and the growth reserve of 7.4 GB kept
# the card half idle). A settled shared client (share proven, up DECL_YOUNG s) runs at a steady size and spikes at the load of
# each segment (5.2 to 5.4 GB real, back to 2 to 3 within the minute). Spikes of the clients of one KEY are counted ONE at a
# time: each client is reserved up to its steady size, and the group gets one spike, the largest it has shown. A new client
# of the KEY counts at the largest steady size of its group and brings its spike into the same max. LOW_MEM, the per-job caps
# and the stop of the newest heavy job under MEM_CRIT stay the guards of a rare double spike.
def settled_client(x): return bool(x.get('gshared') and x.get('share_ok') and x.get('rmem') is not None and now() - x.get('started', now()) >= DECL_YOUNG)
def csteady(x): return max(x.get('rmem', 0.0), x.get('wmax', 0.0) if x.get('wmax', 0.0) < LOAD_FRAC * x.get('rpeak', 0.0) else 0.0)
# 2026-11-24 00:10 (arena test, 384 games of the live client sampled every 2 s): the segment load spike is mapped FILE pages
# (RSS 5.3 GB with anon 1.16 GB at 11 s, RSS 1.36 GB at 20 s), and anon peaks only 0.13 GB above its median. Mapped file
# pages are page cache, which MemAvailable already holds, so a client's spike is counted on anon + shmem once its anon
# peak has been watched for ASPIKE_SEEN s (a segment load falls in that time); before that the old real-memory spike.
ASPIKE_SEEN = 1200.0
def cspike(x):
    if 'apeak' in x and now() - x.get('apeak_t0', now()) >= ASPIKE_SEEN: return max(0.0, x['apeak'] - x.get('amem', 0.0))
    return max(0.0, x.get('rpeak', 0.0) - csteady(x))
# 2026-11-24 09:20 (the coordinator's 09:13: two card clients, card 58 to 66%; the guard counted growth twice). A client's
# growth is its T1/T2 game tables, which follow its games in flight (architecture's mallinfo2 run, N/luck_mall, 2,000 games:
# 0.40 GB of tables at 30 s, 2.00 GB at 600 s, about 2 MB a late game; the rest of the heap flat). So a client is counted to
# its expected long-run size, CEIL_BASE + flight x CEIL_PER (F1024: 5.0 GB; the 5.7 h live client holds 4.52 anon, peak 5.05),
# raised to the largest anon peak a client of the same flight showed after CEIL_OLD s. Its room is that size less its present
# size. The spike of a KEY is no longer its real peak less its steady size, which counted the same 1.3 GB twice for a young
# client (room up to rpeak plus spike rpeak - steady) and was mostly mapped file pages (page cache, in MemAvailable): it is
# SPIKE_MIN GB, or the anon peak above the expected size once that is watched.
CEIL_BASE, CEIL_PER, CEIL_OLD, SPIKE_MIN = 3.0, 2.0 / 1024, 3600.0, 0.5
def cflight(x):
    f = str(x.get('gflight') or '')
    if not f.isdigit(): f = (x.get('gshape') or gshape(x)).split('|')[0][1:]
    return int(f) if f.isdigit() else 1024
CEIL_SLACK = 0.5
# 10:25 G2048_TSHRINK=1 (architecture, round 1, 1,000 games at F1024: peak T1/T2 767 MB against 2,234, RssAnon at the end 2.20 GB
# against 3.94, same bytes): fixed 1.2 GB + 0.75 MB a game in flight + slack, F1024 2.35 GB, F512 2.0 GB
CEIL_BASE_TS, CEIL_PER_TS = 1.6, 1.0 / 1024   # 10:30: 1 MB a game, a late-only flight (architecture: luck_v23 on split28672, T1/T2 peak 1,017 MB at F1024); F1024 2.6 GB
def tshrink_on(x):
    v = (x.get('env') or {}).get('G2048_TSHRINK')
    if v is not None: return v == '1'
    conf = (x.get('env') or {}).get('PLAYER_CONF') or 'runs/player.conf'
    if not conf.startswith('/'): conf = os.path.join(ROOT, conf)
    try: return any(l.strip() == 'export G2048_TSHRINK=1' for l in open(conf))
    except OSError: return False
def lev_on(x):
    """17:10: the client plays with the depth-2 card path of luck_v25 (G2048_LEV not 0, from its env or its conf)"""
    v = (x.get('env') or {}).get('G2048_LEV')
    if v is not None: return v.strip() not in ('', '0')
    conf = (x.get('env') or {}).get('PLAYER_CONF') or 'runs/player.conf'
    if not conf.startswith('/'): conf = os.path.join(ROOT, conf)
    try:
        for l in open(conf):
            l = l.strip()
            if l.startswith('export ') and 'G2048_LEV=' in l: return l.split('G2048_LEV=', 1)[1].split()[0] not in ('', '0')
    except OSError: pass
    return False
# 17:10 (the coordinator): under v25 one client keeps its server about 95% busy and two fill the card (architecture: 35,500
# games/h on 1.6 cores against 40,300 on 3.5 for v24), so a card filler is a third client only while no CPU job waits for cores
CARD_CAP_V25 = 2
def cceil(x, jobs):
    # 10:22: a client that has run CEIL_OLD s has shown its late-stage size (the tables reach it in about 10 min, mallinfo2
    # run): its own anon peak plus CEIL_SLACK is the better figure (speed_1124_085818 at 1 h: peak 3.86 GB against 5.0 modelled)
    if x.get('state') == 'running' and 'apeak' in x and now() - x.get('started', now()) >= CEIL_OLD: return min(x['ram'], max(x['apeak'] + CEIL_SLACK, x.get('amem', 0.0)))
    f = cflight(x); c = (CEIL_BASE_TS + f * CEIL_PER_TS) if tshrink_on(x) else (CEIL_BASE + f * CEIL_PER)
    for y in jobs:
        if y['state'] == 'running' and y.get('gshared') and 'apeak' in y and now() - y.get('started', now()) >= CEIL_OLD and cflight(y) == f: c = max(c, y['apeak'])
    return min(x['ram'], c)
def cspike2(x, jobs):
    if 'apeak' in x and now() - x.get('apeak_t0', now()) >= ASPIKE_SEEN: return max(SPIKE_MIN, x['apeak'] - max(x.get('amem', 0.0), cceil(x, jobs)))
    return SPIKE_MIN
def client_prof(jobs, key):
    cs = [x for x in jobs if x['state'] == 'running' and not x.get('requeue') and settled_client(x) and x['gshared'][0] == key]
    return (max(csteady(x) for x in cs), max(cspike2(x, jobs) for x in cs)) if cs else None
POOL = float(os.environ.get('G2048_Q_POOL', 0.5))
def room_total(jobs, fn, extra=()):
    """GB of room of the running non-filler jobs: fn(x) each, except settled shared clients (one spike per KEY, see above).
    2026-11-27 18:20 (cand74): pooled. In the start formula (fn is growth_room) the largest single room counts in full and the
    others at POOL of their sum, because the peaks of different jobs do not fall together (week's log: the summed room has
    correlation -0.03 with the real fall of available memory in the next 30 minutes and 3.3 of 5.0 GB of it are never used;
    Bashir et al., EuroSys 2021: the sum of task peaks is about 50% above the machine's peak). Seen 18:13: 9.4 GB of room
    for six jobs, of which only the u8x solve's 2.6 GB is a known swing, held five 1 GB jobs of value 64 with 10.1 GB
    available. The strict test (strict_fails) keeps the plain sum, so a start that needs the pooling is tagged relaxed and
    the brake stops it first."""
    tot, spike, parts, warm = 0.0, {}, [], []
    for x in jobs:
        if x['state'] != 'running' or x.get('requeue') or x.get('filler'): continue
        parts.append(tot); warm.append(warm_job(x))
        if settled_client(x):
            # 08:45: up to its own real peak, not only its steady size: re-read clients grow during a run (1.76 GB at 31 s,
            # 2.60 GB at 342 s, 4.4 to 4.6 GB after 1 to 2 h; sched/mem/A_base.trace)
            # 09:20: up to its expected long-run size (cceil), or its own anon peak when larger; the key's spike apart (cspike2)
            k = x['gshared'][0]; tot += max(0.0, min(x['ram'], max(csteady(x), x.get('apeak', 0.0), cceil(x, jobs))) - x.get('rmem', 0.0)); spike[k] = max(spike.get(k, 0.0), cspike2(x, jobs))
        elif x.get('gshared') and fn is decl_room: tot += max(0.0, cceil(x, jobs) + CEIL_SLACK - x.get('rmem', x.get('mem', 0.0)))   # 10:45: a young client in decl_left counted its 8 GB cap (speed_1124_103329: 6.0 GB of room at 2 GB real; expected 2.6)
        elif x.get('gshared'): tot += max(fn(x), max(0.0, cceil(x, jobs) - x.get('rmem', x.get('mem', 0.0))))   # 09:20: a young client grows to its tables too (1.7 GB at 30 s, 5 GB later)
        elif x.get('fullroom'):
            # 17:35 (Lean's profile of the union: under 12 GB until tile sum 32592, then 17 to 18.5 GB to the end): a job with
            # --fullroom counts its room up to its declaration, whatever its measured peak, so no job takes the memory of its late
            # peak. Its --early GB is the cap counted for card fillers only, because they step aside (stepaside) before the peak.
            cap = x['ram']
            # 18:15 (the coordinator): also for jobs whose estimate ends before the early phase ends (EARLY_S after its start)
            ee = early_end(x) - 300
            if x.get('early') and extra and all(card_filler(e) or (est_wall(e) is not None and now() + est_wall(e) <= ee) for e in extra): cap = min(cap, x['early'])
            tot += max(0.0, cap - x.get('rmem', x.get('mem', 0.0)))
        else: tot += fn(x)
    for e in extra:
        g = e.get('gshared'); pr = client_prof(jobs, g[0]) if g else None
        if pr: spike[g[0]] = max(spike.get(g[0], 0.0), pr[1])
    if fn is growth_room and not _STRICT[0] and POOL < 1.0:
        parts.append(tot); each = [b - a for a, b in zip(parts, parts[1:])]
        full = sum(e for e, w in zip(each, warm) if w)   # cand78: warm-up rooms in full, outside the pooling
        rest = [e for e, w in zip(each, warm) if not w] + list(spike.values())
        m = max(rest) if rest else 0.0
        return full + m + POOL * (sum(rest) - m)
    return tot + sum(spike.values())
# 2026-11-24 08:45 (the coordinator's 08:42 question): a new client of a settled group was counted at the GROUP's steady size
# only. asp0 (tech_1124_071256, techA/surv/asp.sh, --ram 12) started at 08:24:45 and again at 08:32:53 counted at about 5 GB,
# took 11.1 GB real within 5 min, and MemAvailable fell to 1.7 GB (08:29:49, the critical stop) and 2 GB (08:41). A client now counts at least its own size: the largest real peak its command (mem_key)
# had in the ledger or in an earlier attempt of the same job, else its declaration when that is above CLIENT_STD GB (the usual
# client declaration; a larger one says the job knows it is larger).
CLIENT_STD = 8.0
_cown = {'t': 0.0, 'm': {}}
def client_own(e, jobs):
    if now() - _cown['t'] > 300:
        m = {}
        try:
            for l in open(Q + '/ledger.jsonl'):
                if '"rpeak_gb"' not in l: continue
                try: r = json.loads(l)
                except ValueError: continue
                # 18:45: never above the cgroup peak (speed_1124_091836 read rpeak 5.53 GB with a cgroup peak of 3.72: summed RSS
                # counts pages shared between its processes twice)
                if r.get('mkey'): m.setdefault(r['mkey'], []).append(min(r['rpeak_gb'], r['peak_gb']) if r.get('peak_gb') else r['rpeak_gb'])
        except OSError: pass
        _cown.update(t=now(), m={k: max(v[-3:]) for k, v in m.items()})   # 10:36: the last 3 runs of the command, so a fix (asp.sh: ASP_FLIGHT 128, TSHRINK) lowers its count
    # 12:40: a running copy counts at its anon peak when that is watched: its real peak holds the mapped table files of a load
    # (page cache, in MemAvailable; the F512 basegen filler: real peak 5.5 GB, anon peak 2.0), which kept a third filler out
    pk = lambda x: x['apeak'] if 'apeak' in x and now() - x.get('apeak_t0', now()) >= ASPIKE_SEEN else x.get('rpeak', 0.0)
    k = mem_key(e); own = max(_cown['m'].get(k, 0.0), pk(e))
    for x in jobs:
        if x is not e and mem_key(x) == k and x.get('rpeak'): own = max(own, pk(x))
    if own > 0: return min(e['ram'], own)
    return e['ram'] if e['ram'] > CLIENT_STD else 0.0
# 23:20: a client that joins a settled group has its steady size and the group's spike already counted, so it needs
# CLIENT_LOW GB left, not LOW_MEM. MEM_CRIT (2 GB) still stops the newest heavy job on a double spike.
CLIENT_LOW = 2.5
# 17:25 (the coordinator's option (a)): ONE card filler beside a running heavy CPU job (the union, 19 GB declared, real peak
# 17 to 18.5 GB by Lean's estimate) may start with CLIENT_LOW_BESIDE GB left, because card_mem_stop stops it for good under
# CARD_STOP_AVAIL GB available, before mem_critical could reach the heavy job
CLIENT_LOW_BESIDE = 2.0
def early_end(H):   # 2026-11-24 19:20 (Lean's timeline: early phase to about 22:15): set NAME --earlyuntil HH:MM, else EARLY_S after its start
    return H.get('early_until') or H.get('started', now()) + EARLY_S
EARLY_S = 6000.0   # 18:15: the early phase of a --fullroom job ends this long after its start at the latest (Lean: 32608 at about 1 h 50 min)
SHORT_REAL, SHORT_REAL_MAX = 5.0, 2.0   # cand74: a fast-lane job of SHORT_REAL_MAX GB or less starts with SHORT_REAL GB really left after its declaration
SHORT_SMALL = 1.0  # 19:40: a fast-lane job declared at this many GB or less
SHORT_LOW = 2.0    # 19:40: starts with this many GB left in the formula
LATE_MAX = 1.0     # 18:15 (the coordinator): beside a --fullroom job in its late phase, no job above this many GB starts
def low_for(j, jobs):
    if j.get('lowmem') is not None: return j['lowmem']   # 18:15: a per-job start floor (the union: 1.0, the coordinator)
    if card_filler(j) and any(x['state'] == 'running' and not x.get('gpu') and not x.get('filler') and x['ram'] > HEAVY for x in jobs) \
            and not any(x['state'] == 'running' and x.get('gshared') and not x.get('requeue') for x in jobs): return CLIENT_LOW_BESIDE
    return CLIENT_LOW if j.get('gshared') and client_prof(jobs, j['gshared'][0]) else PLAN_LOW if relax_ok(j) else LOW_MEM   # cand72
def mem_left(jobs, extra=()):
    """the one memory formula of every start (the coordinator, 2026-11-21 17:10): MemAvailable less the growth room of the
    running non-filler jobs less the declared memory of the jobs in `extra` (a shared network held, or shared among them,
    counts once). Fillers are at their present memory, which MemAvailable holds already. A start needs LOW_MEM GB left."""
    room = room_total(jobs, growth_room, extra)
    gk = gkeys(jobs) if any(x.get('gshared') for x in jobs) else {}
    room += sum(max(0.0, GSRV_RAM - gsrv(k)['mem']) for k in gk)   # a shared-weight server may still grow to its MemoryMax
    sh = dict(shared_held(jobs)); need = 0.0
    for e in extra:
        g = e.get('gshared')
        if g and g[0] not in gk: need += GSRV_RAM; gk = dict(gk, **{g[0]: g[1]})   # its server starts with it
        k = e.get('shared'); n = learned(e, jobs)
        # 17:50 (the coordinator): the mirror of --early. A --fullroom job with --early counts its own need at the early GB
        # while card fillers run: they step aside before it can need more (stepaside, the 3.5 GB hard yield behind it)
        if e.get('early') and e.get('fullroom') and any(x['state'] == 'running' and card_filler(x) and not x.get('requeue') for x in jobs): n = min(n, e['early'])
        pr = client_prof(jobs, g[0]) if g else None
        if pr: need += max(pr[0], client_own(e, jobs), cceil(e, jobs)); continue
        if g: need += max(client_own(e, jobs), cceil(e, jobs)); continue   # 13:07: the first client of a key too (no settled group: it counted its 6 GB cap, and the card sat at 0%)   # a new client of a settled group: its steady size (its spike is in room_total), or its own size when larger (08:45)
        if k:
            n -= min(k[1], sh.get(k[0], 0.0)); sh[k[0]] = max(sh.get(k[0], 0.0), k[1])
        need += n
    return mem_avail_gb() - room - need
def mem_text(jobs, extra):
    room = room_total(jobs, growth_room, extra)
    lo = low_for(extra[0], jobs) if len(extra) == 1 else LOW_MEM
    return f"{mem_avail_gb():.1f} GB available, {room:.1f} of growth room of running jobs, it would leave {mem_left(jobs, extra):.1f}, under {lo:g}"


def gpu_reserve(j, jobs):
    """GB of the memory budget that a yielding job leaves for the GPU job of another role"""
    other = [x for x in jobs if x.get('gpu', 0) >= 1000 and x.get('kind') != j.get('kind')]
    if any(x['state'] == 'running' for x in other): return 0.0   # the card is taken: its job is in the budget already
    q = [x['ram'] for x in other if x['state'] == 'queued' and not heavy_block(x, jobs)]
    if q: return max(q)
    r = [x for x in other if x['state'] in ('done', 'failed') and now() - x.get('ended', 0) < GPU_RECENT]
    return max(r, key=lambda x: x.get('ended', 0))['ram'] if r else 0.0
def make_room(j, jobs):
    """a queued GPU job j has room on the card and waits for memory: stop yielding jobs, newest first, until the budget fits"""
    if not yield_helps(j, jobs): return False   # 2026-11-25 20:20
    vict = sorted((x for x in jobs if x['state'] == 'running' and x.get('yields') and not x.get('requeue') and not x.get('external') and x.get('unit')), key=lambda x: -x.get('started', 0))
    take = []
    for x in vict:
        if mem_left(jobs, [j]) + sum(v.get('rmem', v.get('mem', 0.0)) for v in take) >= LOW_MEM: break
        take.append(x); x['requeue'] = True
    if not take or mem_left(jobs, [j]) + sum(v.get('rmem', v.get('mem', 0.0)) for v in take) < LOW_MEM:
        for x in take: x.pop('requeue', None)
        return False
    for x in take:
        subprocess.run(['systemctl', '--user', 'stop', '--no-block', x['unit'] + '.scope'], capture_output=True, timeout=30)
        # 2026-11-24 20:25: the yield hold as in evict_fillers (20:24:29 the basegen client yielded to architecture's
        # speed_1124_201832 and started again 2 s later, before the waiter could)
        if x.get('filler'): x['yhold'] = (j['id'], now())
        print(f"{time.strftime('%m-%d %H:%M:%S')} yield: {x['name']} is stopped and goes back to the queue: {j['name']} (GPU) waited for memory", flush=True)
    return True
def gpu_why(j, jobs):
    free, _ = gpu_now(); plan = gpu_plan_free(jobs)
    k = (j.get('gshared') or [None])[0]; srv = gsrv_held(k) if k and k in gsrv_mine() else 0
    best = card_empty_free(jobs) - srv   # 01:12: the most it can ever get (its own server stays)
    never = f"; NEVER FITS: at most {best} MiB with the {k} server resident ({srv} MiB), lower its --gpu or split it" if gpu_need(j, jobs) + GPU_MARGIN > best else ''
    return f"GPU: {free} MiB free" + (f", {free - plan} of them promised to running jobs that have not taken them yet" if plan < free else '') + f", needs {gpu_need(j, jobs)} + {GPU_MARGIN}" + never
def gpu_check(jobs):
    """the daemon, every plan: what every running job holds on the GPU against what it declared"""
    _, procs = gpu_now()
    if not procs: return
    for x in jobs:
        if x['state'] != 'running': continue
        held = gpu_held(x)
        if held > 0 and x.get('gshared') and ('gflight' not in x or 'gbin' not in x): gflight_seen(x, procs)   # cand70: or its binary
        if held > x.get('gpu_real', 0):
            x['gpu_real'] = held
            if held > 1.1 * x.get('gpu', 0) + 50 and held > x.get('gpu_warned', 0) * 1.1:
                x['gpu_warned'] = held
                print(f"{time.strftime('%m-%d %H:%M:%S')} WARNING: {x['name']} declared {x.get('gpu', 0)} MiB of the GPU and holds {held} MiB: counted with {held} from now on; declare it with --gpu MIB", flush=True)
def alive(pid):
    try:
        return open(f'/proc/{pid}/stat').read().rsplit(')', 1)[1].split()[0] != 'Z'
    except OSError: return False
def pstart(pid):
    """start time of a process (clock ticks since boot), to tell it from a later process with the same PID"""
    try: return int(open(f'/proc/{pid}/stat').read().rsplit(')', 1)[1].split()[19])
    except (OSError, ValueError, IndexError): return None
def waiter_gone(j):
    w = j.get('waiter')
    return bool(w) and pstart(w[0]) != w[1]
def cpus_of(cores, smt): return sorted(c for k in cores for c in ([2 * k, 2 * k + 1] if smt else [2 * k]))
def job_cpus(x):
    """2026-11-24 19:35 (the coordinator: scale 1 at RAYON 11 on 6 cores, one second thread kept for a card client): the cpus of
    job x, less the second threads of its last --spare cores, which only card fillers may use (spare_seconds)"""
    c = cpus_of(x['corelist'], x['smt']); n = int(x.get('spare') or 0)
    if n and x['smt'] and x['corelist']: drop = sorted(2 * k + 1 for k in x['corelist'])[-n:]; c = [v for v in c if v not in drop]
    return c
def spare_seconds(jobs):
    """the second threads that running --spare jobs leave out, less those a guest uses: for card fillers only"""
    taken = {c for x in jobs if x['state'] == 'running' and (x.get('short') or x.get('low') or x.get('idle_cpus')) for c in x.get('cpus', [])}
    out = []
    for x in jobs:
        if x['state'] == 'running' and x.get('spare') and x['smt'] and x['corelist']:
            out += [c for c in cpus_of(x['corelist'], True) if c not in x.get('cpus', []) and c not in taken]
    return sorted(out)
def idle_seconds(jobs):
    """the second threads (CPU 2k + 1) of the cores of running memory-bound jobs that no short or low job uses"""
    taken = {c for x in jobs if x['state'] == 'running' and (x.get('short') or x.get('low') or x.get('idle_cpus')) for c in x.get('cpus', [])}
    out = {2 * k + 1 for x in jobs if x['state'] == 'running' and not x.get('short') and not x.get('low') and not x.get('quiet') and not x['smt'] for k in x['corelist']}
    # 2026-11-23 23:45 (throughput idea 9, SMT co-packing): the second thread of each core of a card job that used under
    # SOAK_UTIL of its threads since the last plan. Card jobs wait on the card; a low job runs there at SCHED_IDLE (start),
    # so it only takes cycles the card job leaves. Jobs that measure time (--timed) are left alone.
    out |= {2 * k + 1 for x in jobs if x['state'] == 'running' and x.get('gpu') and not x.get('timed') and not x.get('quiet') and not x.get('short') and not x.get('low')
            and x.get('util', 1.0) < SOAK_UTIL and now() - x.get('started', now()) > 120 for k in x['corelist']}
    return sorted(c for c in out if c not in taken)
def guest_seconds(jobs):
    """2026-11-24 19:05: the idle second threads that --low jobs use. A low job runs at nice 19 and takes the cycles others leave,
    so a card filler (nice 10) may share them. Seen 18:57: math_1124_184029 (--low) held threads 7 and 13 and the card sat at 0%."""
    other = {c for x in jobs if x['state'] == 'running' and (x.get('short') or x.get('idle_cpus')) for c in x.get('cpus', [])}
    low = {c: eff_value(x) for x in jobs if x['state'] == 'running' and x.get('low') for c in x.get('cpus', [])}   # the low job of least value first
    base = {2 * k + 1 for x in jobs if x['state'] == 'running' and not x.get('short') and not x.get('low') and not x.get('quiet') and not x['smt'] for k in x['corelist']}
    return sorted((c for c in low if c in base and c not in other), key=lambda c: (low[c], c))
def low_cpus(j, jobs):
    """2026-11-24 20:30: the threads a --low job may take: idle second threads; a card client also takes the threads that --spare
    jobs leave and shares a low job's thread (20:27: architecture's speed_1124_201832, --low, waited on "0 idle" with the card idle
    while the card filler path would have placed it)"""
    c = idle_seconds(jobs)
    if card_client(j): c = c + [x for x in spare_seconds(jobs) if x not in c]; c = c + [x for x in guest_seconds(jobs) if x not in c]
    else: c = [x for x in c if x not in late_seconds(jobs)]   # 20:50: not the critical path's threads after its step aside
    return c
def late_seconds(jobs):
    """2026-11-24 20:50 (the coordinator: the union slowed from 0.00403% to 0.00366% of its states a second, and Lean says the --low
    jobs on its second threads slow it; it is the night's critical path): the threads of the cores of a --fullroom job after
    its step aside (late). From then on only card clients (about 20% of a thread) share them; CPU --low and fast-lane jobs do not"""
    # 20:55 (the coordinator): or at once for a job set --noguests 1 (the union, from 20:55)
    return {c for x in jobs if x['state'] == 'running' and ((x.get('fullroom') and x.get('late')) or x.get('noguests')) for k in x['corelist'] for c in (2 * k, 2 * k + 1)}
SOAK_UTIL = 0.75
LOW_NICE = 19   # nice of a --low job (2026-11-24 00:45)
def free_cores(jobs):
    used = {k for j in jobs if j['state'] == 'running' and not j.get('short') for k in j['corelist']}
    return [k for k in range(NCORES - 1, -1, -1) if k not in used]
def ppid_of(pid):
    try: return int(open(f'/proc/{pid}/stat').read().rsplit(')', 1)[1].split()[1])
    except (OSError, ValueError, IndexError): return -1
def tree(pid):
    kids = {}
    for p in os.listdir('/proc'):
        if p.isdigit():
            try: kids.setdefault(int(open(f'/proc/{p}/stat').read().rsplit(')', 1)[1].split()[1]), []).append(int(p))
            except OSError: pass
    out, todo = [], [pid]
    while todo: p = todo.pop(); out.append(p); todo += kids.get(p, [])
    return out
# 2026-11-24 12:40 (the coordinator's 12:33, after architecture's SMT test: a CPU job at nice 19 on a card client's threads
# costs the client about +2%, noise): a card filler that waits only for a core shares the core of a running CPU filler, or of
# a CPU job of value SHARE_VALUE or less that is not heavy. The host runs at nice 19 while they share (every thread), the
# guest at nice 10, and the host is back at its own nice when the guest ends. Never a job of value 55 or more, never a heavy
# solve. The host's cpu rate (cpu s per wall s) is logged before and during the share, for architecture's smtchk2.
SHARE_VALUE = 50.0
def set_nice(job, n):
    try: pids = [int(x) for x in open(job['cgroup'] + '/cgroup.procs').read().split()]
    except (OSError, KeyError, TypeError, ValueError): pids = tree(job['pid']) if job.get('pid') else []
    tids = []
    for p in pids:
        try: tids += [int(t) for t in os.listdir(f'/proc/{p}/task')]
        except OSError: pass
    for t in tids:
        try: os.setpriority(os.PRIO_PROCESS, t, n)
        except OSError: pass
    return len(tids)
def own_nice(x): return 5 if x.get('short') else LOW_NICE if x.get('low') else 19 if x.get('filler') else 10
def share_host(j, jobs):
    """a running job whose core card filler j may share, or None"""
    ok = [x for x in jobs if x['state'] == 'running' and x['corelist'] and not x.get('gpu') and not x.get('gshared') and not x.get('paused')
          and not x.get('requeue') and not x.get('shared_by') and x['ram'] <= HEAVY and (x.get('filler') or eff_value(x) <= SHARE_VALUE)
          and not (x.get('short') or x.get('quiet') or x.get('low') or x.get('external') or x.get('timed') or x.get('nopause'))]
    return min(ok, key=lambda x: (not x.get('filler'), eff_value(x), -x.get('started', 0)), default=None)
CARD_GUEST_AFTER = 120.0   # 2026-11-25 18:20 (the coordinator): seconds of an idle card before a queued card client runs as a guest
def guest_host(jobs):
    """2026-11-25 18:20 (the coordinator: the card idled 17:23 to 18:15 with the card filler speed_1125_155423 queued on "cores:
    needs 1, 0 free"; claim() skips --timed jobs and takes no core above the waiter's value): (the running job of least use, one of
    its threads) for a card client to run on as a guest, or None. Not a --fullroom job, a benchmark window, a fast-lane job, a paused, stopping or
    adopted job, nor a thread a guest uses already. Jobs that measure time (--timed) host only when no other job can."""
    taken = {c for x in jobs if x['state'] == 'running' and x.get('idle_cpus') for c in x.get('cpus', [])}
    ok = [x for x in jobs if x['state'] == 'running' and x.get('cpus') and not x.get('fullroom') and not x.get('quiet') and not x.get('short') and not x.get('paused')
          and not x.get('requeue') and not x.get('external') and not x.get('idle_cpus') and any(c not in taken for c in x['cpus'])]
    h = min(ok, key=lambda x: (bool(x.get('timed')), x.get('util', 1.0), x['id']), default=None)
    return (h, [c for c in h['cpus'] if c not in taken][-1]) if h else None
# 2026-11-26 02:30 (the coordinator: can a 7-core job get 7 cores?): card clients are not paused for CPU jobs (09:52 on 11-24)
# and GPU jobs pass the cores-first rule, so with two card clients on cores a 7-core job on 8 cores never started (02:18:
# data_1126_013253 waited beside speed_1126_000852 on core 6 and net_1126_001358 on core 0). A client drives the card from one
# thread (about 25% of it), so for a job of CARD_STEP_CORES or more that has waited AGE s, card clients step off their cores
# onto a guest thread when that lets the job start now; they do not move back onto a free core while it waits (RESERVED)
CARD_STEP_CORES = 4
PACK_ON = os.environ.get('G2048_Q_PACK', '1') == '1'
PACK_AFTER, PACK_UP, PACK_UTIL = 60.0, 120.0, 0.55
def plain_cpu(x):
    return not (x.get('gpu') or x.get('gshared') or x.get('short') or x.get('quiet') or x.get('low') or x.get('filler') or x.get('fullroom') or x.get('timed') or x.get('external') or x.get('nopause') or not x.get('smt', True))
def pack_thread(j, jobs):
    """cand79: (cpu, host) for the one-core job j: the second thread of the core of a running one-core job that uses one thread"""
    if not PACK_ON or j['cores'] != 1 or not plain_cpu(j): return None
    taken = {c for x in jobs if x['state'] == 'running' and x is not j and not x.get('corelist') for c in x.get('cpus', [])}   # guests, low jobs
    best = None
    for h in jobs:
        if h['state'] != 'running' or not plain_cpu(h) or len(h.get('corelist') or []) != 1 or h['cores'] != 1: continue
        if h.get('paused') or h.get('requeue') or h.get('idle_cpus') or h.get('parked') or h.get('lent') or h.get('shared_by') or eff_value(h) > eff_value(j): continue
        age = now() - h.get('started', now())
        if age < PACK_UP or h.get('cpu', 0.0) / age / 2.0 > PACK_UTIL or h.get('util', 1.0) > PACK_UTIL + 0.05: continue
        c = 2 * h['corelist'][0] + 1
        if c in taken: continue
        if best is None or eff_value(h) < eff_value(best[1]): best = (c, h)
    return best
RESERVED = {'name': None}
def guest_thread(x, jobs):
    """a thread for card client x off its core: an idle second thread, a spare or guest thread, or the least used job's"""
    taken = {c for y in jobs if y['state'] == 'running' and y.get('idle_cpus') for c in y.get('cpus', [])} | set(x.get('cpus', []))
    for c in idle_seconds(jobs) + spare_seconds(jobs) + guest_seconds(jobs):
        if c not in taken: return c
    gh = guest_host([y for y in jobs if y is not x])
    return gh[1] if gh and gh[1] not in taken else None
def card_step_off(j, jobs):
    if j['gpu'] or j.get('filler') or j.get('low') or now() - j['added'] <= AGE: return False
    small = j['cores'] < CARD_STEP_CORES   # cand75: a job of fewer cores is served too, but only by clients of strictly lower value
    cl = sorted((x for x in jobs if x['state'] == 'running' and card_client(x) and x['corelist'] and not x.get('requeue') and not x.get('external') and not x.get('host') and not x.get('paused')
                 and (not small or eff_value(x) < eff_value(j))),
                key=lambda x: (not x.get('filler'), eff_value(x), -x.get('started', 0)) if small else (not x.get('filler'), -x.get('started', 0)))
    if len(free_cores(jobs)) + sum(len(x['corelist']) for x in cl) < j['cores']: return False
    plan = []
    if small:
        vict, got = [], len(free_cores(jobs))
        for x in cl:
            if got >= j['cores']: break
            vict.append(x); got += len(x['corelist'])
        keep = [y for y in jobs if y['state'] == 'running' and card_client(y) and y['corelist'] and not y.get('requeue') and not y.get('paused') and y not in vict]
        if not keep: return False   # one core always stays with the card
        taken = {c for y in jobs if y['state'] == 'running' and y.get('idle_cpus') for c in y.get('cpus', [])}
        spots = [c for y in keep for k in y['corelist'] for c in (2 * k + 1, 2 * k)]
        for i, x in enumerate(vict):
            free = [c for c in spots if c not in taken]
            c = free[0] if free else spots[i % len(spots)]
            taken.add(c); plan.append((x, c))
    for x in ([] if small else cl):
        if len(free_cores(jobs)) + sum(len(y['corelist']) for y, _ in plan) >= j['cores']: break
        c = guest_thread(x, jobs)
        if c is None: return False
        plan.append((x, c))
    for x, c in plan:
        back = x['corelist']; x['corelist'] = []; x['idle_cpus'] = [c]; x['cpus'] = [c]; x['boost'] = 0; repin(x, log=False)
        print(f"{time.strftime('%m-%d %H:%M:%S')} card step-off: {x['name']} gives cores {back} to {j['name']} and drives the card from cpu {c}", flush=True)
    return len(free_cores(jobs)) >= j['cores']
def core_reserved(jobs):
    """the job that holds the cores-first place since the last plan still lacks cores: a guest stays off the free cores"""
    h = next((x for x in jobs if x['name'] == RESERVED['name'] and x['state'] == 'queued'), None)
    return h is not None and len(free_cores(jobs)) - 1 < h['cores']
def share_begin(j, x, jobs):
    c = cg_read(x); n = set_nice(x, 19)
    x['shared_by'] = j['id']; x['share_t0'] = now(); x['share_cpu0'] = c[0] if c else None
    before = c[0] / max(1.0, now() - x.get('started', now())) if c else float('nan')
    print(f"{time.strftime('%m-%d %H:%M:%S')} share: card filler {j['name']} runs on core {x['corelist'][0]} of {x['name']} (cpus {j['cpus']}); {x['name']} reniced 19 ({n} threads), its cpu rate before {before:.2f} cpu s a s over its life", flush=True)
def share_tick(jobs):
    """end shares whose guest stopped (host back to its nice, rate logged); a guest whose host ended takes the core"""
    ids = {x['id']: x for x in jobs}
    for x in jobs:
        if not x.get('shared_by'): continue
        g = ids.get(x['shared_by'])
        if x['state'] == 'running' and g is not None and g['state'] == 'running' and not g.get('requeue'): continue
        if x['state'] == 'running':
            c = cg_read(x); n = set_nice(x, own_nice(x)); dt = now() - x.get('share_t0', now())
            rate = (c[0] - x['share_cpu0']) / max(1.0, dt) if c and x.get('share_cpu0') is not None else float('nan')
            print(f"{time.strftime('%m-%d %H:%M:%S')} share ends: {x['name']} back at nice {own_nice(x)} ({n} threads) after {hms(dt)}, its cpu rate while shared {rate:.2f} cpu s a s", flush=True)
        for k in ('shared_by', 'share_t0', 'share_cpu0'): x.pop(k, None)
    for g in jobs:   # 13:45: a guest on idle second threads takes a whole core when one is free
        if g['state'] == 'running' and g.get('idle_cpus') and free_cores(jobs):
            if card_client(g) and core_reserved(jobs): continue   # 2026-11-26 02:30: the free cores are kept for the waiting head
            # cand75: nor while a queued job of higher value waits for cores (18:23: tech_1127_180605, value 57, took core 3 before four jobs of value 64)
            own = g['idle_cpus'][0] // 2
            if g.get('pack') and own in free_cores(jobs):   # cand79: its host has ended, the core passes to it
                g['corelist'] = [own]; g['cpus'] = cpus_of([own], True); g.pop('idle_cpus', None); g.pop('pack', None); repin(g, log=False)
                print(f"{time.strftime('%m-%d %H:%M:%S')} pack: {g['name']} keeps core {own}, its host has ended", flush=True); continue
            if any(q['state'] == 'queued' and not q.get('filler') and (q.get('wait') or '').startswith(('cores', 'value order')) and eff_value(q) > eff_value(g) for q in jobs): continue
            core = free_cores(jobs)[0]; g['corelist'] = [core]; g['cpus'] = cpus_of([core], True); g.pop('idle_cpus', None); g.pop('pack', None); repin(g, log=False)
            print(f"{time.strftime('%m-%d %H:%M:%S')} share: {g['name']} moves from idle second threads to core {core}", flush=True)
    for g in jobs:
        if g['state'] != 'running' or not g.get('host'): continue
        h = ids.get(g['host'])
        if h is not None and h['state'] == 'running' and h.get('shared_by') == g['id']: continue
        core = g['cpus'][0] // 2
        if core in free_cores(jobs):
            g['corelist'] = [core]; g['cpus'] = cpus_of([core], True); repin(g, log=False)
            print(f"{time.strftime('%m-%d %H:%M:%S')} share: {g['name']} keeps core {core}, its host has stopped", flush=True)
        g.pop('host', None)
def cg_read(job):
    """current numbers of the job's cgroup: (cpu seconds, memory now GB, memory peak GB, kills at the cap, real memory
    now GB), or None. Real memory (2026-11-22 09:00) is anon + shmem + file_mapped from memory.stat: memory.current also
    counts the page cache of files the job only read, which the kernel takes back at the cap and MemAvailable counts free"""
    cg = job.get('cgroup')
    if not cg: return None
    try:
        cpu = next(int(l.split()[1]) for l in open(cg + '/cpu.stat') if l.startswith('usage_usec')) / 1e6
        cur = int(open(cg + '/memory.current').read()) / 2**30; peak = int(open(cg + '/memory.peak').read()) / 2**30
        oom = next((int(l.split()[1]) for l in open(cg + '/memory.events') if l.startswith('oom_kill')), 0)
        st = dict(l.split() for l in open(cg + '/memory.stat'))
        real = sum(int(st.get(k, 0)) for k in ('anon', 'shmem', 'file_mapped')) / 2**30
        anon = sum(int(st.get(k, 0)) for k in ('anon', 'shmem')) / 2**30   # 2026-11-24 00:10: the part MemAvailable does not hold
        return cpu, cur, peak, oom, real, anon
    except (OSError, StopIteration): return None
def proc_cpu(pid):
    """CPU seconds of a process tree (for adopted jobs, which have no cgroup of their own)"""
    t = 0
    for p in tree(pid):
        try: f = open(f'/proc/{p}/stat').read().rsplit(')', 1)[1].split(); t += (int(f[11]) + int(f[12]) + int(f[13]) + int(f[14])) / os.sysconf('SC_CLK_TCK')
        except OSError: pass
    return t
def last_line(path):
    try:
        with open(path, 'rb') as f:
            f.seek(0, 2); n = f.tell(); f.seek(max(0, n - 2000)); ls = [l for l in f.read().decode('utf8', 'replace').splitlines() if l.strip()]
            return ls[-1][:150] if ls else ''
    except OSError: return ''


def quiet_running(jobs): return next((x for x in jobs if x['state'] == 'running' and x.get('quiet')), None)
def quiet_last():
    try: return float(open(Q + '/quiet_last').read())
    except (OSError, ValueError): return 0.0


def freeze_others(jobs):
    """freeze every running job for a benchmark window. The record and the watchdog come first: whatever happens to the
    daemon after this line, the jobs are resumed QUIET_LIMIT + 10 s from now at the latest."""
    units = [x['unit'] + '.scope' for x in jobs if x['state'] == 'running' and x.get('unit') and not x.get('external') and not x.get('paused')]   # a paused filler stays paused after the window
    pids = [p for x in jobs if x['state'] == 'running' and x.get('external') for p in tree(x['pid'])]
    with open(Q + '/frozen.json.tmp', 'w') as f: json.dump(dict(units=units, pids=pids, t=now()), f)
    os.replace(Q + '/frozen.json.tmp', Q + '/frozen.json')
    undo = '; '.join([f'systemctl --user thaw {shlex.quote(u)}' for u in units] + [f'kill -CONT {p}' for p in pids] + ['true'])
    subprocess.run(['bash', '-c', f'(setsid bash -c {shlex.quote(f"sleep {QUIET_LIMIT + 10:.0f}; {undo}")} > /dev/null 2>&1 < /dev/null &)'], timeout=10)
    for u in units: subprocess.run(['systemctl', '--user', 'freeze', u], capture_output=True, timeout=10)
    for p in pids:
        try: os.kill(p, signal.SIGSTOP)
        except OSError: pass
    print(f"{time.strftime('%m-%d %H:%M:%S')} benchmark window: froze {len(units)} jobs and {len(pids)} adopted processes", flush=True)


def thaw_all():
    """resume what freeze_others froze (harmless when nothing is frozen)"""
    try: rec = json.load(open(Q + '/frozen.json'))
    except (OSError, ValueError): return
    for u in rec['units']:
        try: subprocess.run(['systemctl', '--user', 'thaw', u], capture_output=True, timeout=10)
        except Exception: pass
    for p in rec['pids']:
        try: os.kill(p, signal.SIGCONT)
        except OSError: pass
    try: os.unlink(Q + '/frozen.json')
    except OSError: pass
    print(f"{time.strftime('%m-%d %H:%M:%S')} benchmark window closed after {now() - rec['t']:.0f} s: {len(rec['units'])} jobs resumed", flush=True)


def repin(job, log=True):
    """pin every thread of the job to its present cpus (the same taskset the start uses)"""
    try: pids = [int(x) for x in open(job['cgroup'] + '/cgroup.procs').read().split()]
    except (OSError, KeyError, TypeError, ValueError): pids = tree(job['pid'])
    for p in pids: subprocess.run(['taskset', '-a', '-p', '-c', ','.join(map(str, job['cpus'])), str(p)], capture_output=True, timeout=10)
    if log: print(f"{time.strftime('%m-%d %H:%M:%S')} pin {job['name']}: cores {sorted(job['corelist'])} cpus {job['cpus']} ({len(pids)} processes)", flush=True)


def held_cores(jobs):
    """cores held per role by the running jobs (short jobs share cores and are not counted)"""
    h = {}
    for x in jobs:
        if x['state'] == 'running' and not x.get('short'): h[x.get('kind')] = h.get(x.get('kind'), 0) + len(x['corelist'])
    return h


def claim(j, jobs):
    """cores for the queued job j, taken from running jobs by the rule of the floors (top of the file): from the roles
    above their floor, and for a job that feeds the GPU also from its own role. True when enough cores are free afterwards."""
    need, usable, left = claim_plan(j, jobs)
    if need <= 0 and not usable: return True
    if need > 0: return False
    k = j.get('kind')
    why = 'the GPU is free for it' if j['gpu'] else f"its role {k} is under its floor of {FLOOR.get(k, 0)} cores" if FLOOR.get(k, 0) > held_cores(jobs).get(k, 0) else f"value {j['value']:g}, the first job that waits for cores"
    changed = [x for x in usable if left[x['id']] < len(x['corelist'])]
    return claim_apply(j, jobs, usable, left, changed, why)
def claim_plan(j, jobs):
    """2026-11-25 20:20: the counting of claim() without side effects: (cores still missing, usable jobs, cores each keeps)"""
    need = j['cores'] - len(free_cores(jobs))
    if need <= 0: return need, [], {}
    held = held_cores(jobs); k = j.get('kind')
    usable = [x for x in jobs if x['state'] == 'running' and x['corelist'] and not (x.get('short') or x.get('quiet') or x.get('low') or x.get('gpu') or x.get('timed') or x.get('external') or x.get('parked') or x.get('filler'))]   # fillers are paused instead
    # 18:42: never from a --fullroom job (the union) or a job of higher value (the cand plan of 18:41 took two of the union's
    # six cores for value-50 and value-57 jobs whose roles were under their floors)
    # 2026-11-27 18:10 (cand73): strictly lower value for a CPU claim. Seen 18:04:02: net_1127_180310 (value 59, 22 min) took two of
    # the four cores of the u8x solve (value 59, the job the whole evening waits for) because its role was under a floor of 6
    usable = [x for x in usable if not x.get('fullroom') and (eff_value(x) < eff_value(j) or (j['gpu'] and eff_value(x) <= eff_value(j)))]
    room = {kind: held.get(kind, 0) - FLOOR.get(kind, 0) for kind in held}   # cores a role may still lose
    left = {x['id']: len(x['corelist']) for x in usable}                    # cores every job keeps in the plan
    order = lambda xs: sorted(xs, key=lambda x: (x['value'], -room.get(x.get('kind'), 0), -x['started']))
    groups = [(False, order([x for x in usable if x.get('kind') != k and room.get(x.get('kind'), 0) > 0]))]
    if j['gpu']: groups.append((True, order([x for x in usable if x.get('kind') == k])))
    for own, grp in groups:
        for x in grp:   # first the jobs of several cores: each keeps one
            if need <= 0: break
            n = min(need, left[x['id']] - 1) if own else min(need, left[x['id']] - 1, room[x.get('kind')])
            if n > 0:
                left[x['id']] -= n; need -= n
                if not own: room[x.get('kind')] -= n
        for x in grp:   # then jobs of one core: they go on to share the cores of another job of their role
            if need <= 0: break
            if left[x['id']] != 1 or (not own and room[x.get('kind')] < 1): continue
            if not any(y is not x and y.get('kind') == x.get('kind') and left[y['id']] >= 1 for y in usable): continue
            left[x['id']] = 0; need -= 1
            if not own: room[x.get('kind')] -= 1
    return need, usable, left
def claim_apply(j, jobs, usable, left, changed, why):
    for x in changed:   # the jobs that keep cores first: the parked ones follow them
        if left[x['id']] == 0: continue
        give = sorted(x['corelist'])[left[x['id']]:]; x['corelist'] = sorted(x['corelist'])[:left[x['id']]]; x['cpus'] = job_cpus(x)
        print(f"{time.strftime('%m-%d %H:%M:%S')} claim: {x['name']} gives cores {give} to {j['name']} ({why}) and keeps {x['corelist']}", flush=True)
        repin(x)
    for x in changed:
        if left[x['id']] != 0: continue
        host = max((y for y in usable if y is not x and y.get('kind') == x.get('kind') and left[y['id']] >= 1), key=lambda y: left[y['id']])
        give = x['corelist']; x['corelist'] = []; x['parked'] = host['id']; x['cpus'] = cpus_of(host['corelist'], x['smt'])
        print(f"{time.strftime('%m-%d %H:%M:%S')} claim: {x['name']} gives core {give} to {j['name']} ({why}) and shares the cores of {host['name']}", flush=True)
        repin(x)
    return True


def sync_parked(jobs):
    """a parked job follows the cores of its host; when the host has ended it takes a free core, or another host of its role"""
    run = {x['id']: x for x in jobs if x['state'] == 'running'}
    for x in run.values():
        if not x.get('parked'): continue
        h = run.get(x['parked'])
        if h is None or not h['corelist']:
            fc = free_cores(jobs)
            if fc:
                x['corelist'] = [fc[0]]; x['cpus'] = job_cpus(x); del x['parked']
                print(f"{time.strftime('%m-%d %H:%M:%S')} claim ends: {x['name']} has core {x['corelist']} of its own again", flush=True); repin(x); continue
            hs = [y for y in run.values() if y is not x and y.get('kind') == x.get('kind') and y['corelist']]
            if not hs: continue
            h = max(hs, key=lambda y: len(y['corelist'])); x['parked'] = h['id']
        cp = cpus_of(h['corelist'], x['smt'])
        if cp != x['cpus']: x['cpus'] = cp; repin(x)


CARD_CORES = int(os.environ.get('G2048_Q_CARDCORES', 4))
CARD_MIN_GPU = int(os.environ.get('G2048_Q_CARDMIN', 1000))   # MiB of card memory that makes a job a card job (an env for tests)
def card_boost(j, jobs):
    """cores for a card job at its start (2026-11-22 01:30, measured by the architecture agent, 500 games from empty, same
    bytes: 2 cores 628 s, 4 cores 540 s, 6 cores 534 s). The card is the bottleneck, so a GPU job that declared fewer than
    CARD_CORES takes up to CARD_CORES: free cores first, then cores of fillers. Not when a job that is not a filler waits for
    cores. The extra cores go back (unboost) when such a job waits later. Its thread count is fixed at the start, so a job
    that gives cores back runs its threads on fewer cpus. None when there is nothing to add."""
    n = j['cores']
    top = CLIENT_MAX if j.get('gshared') and CLIENT_CORES else CARD_CORES   # 13:40: a shared client grows to CLIENT_MAX
    if cardmib(j) < CARD_MIN_GPU or j.get('filler') or n >= top or j.get('noboost'): return None
    if any(x['state'] == 'queued' and x is not j and not x.get('filler') and (x.get('wait') or '').startswith('cores') for x in jobs): return None
    for w in range(top - n, 0, -1):
        lack = n + w - len(free_cores(jobs))
        if lack <= 0 or pause_fillers(lack, jobs, f"{j['name']} (card cores)", card=True): break
    fc = free_cores(jobs); extra = max(0, min(top - n, len(fc) - n))
    if not extra: return None
    j['boost'] = extra
    print(f"{time.strftime('%m-%d %H:%M:%S')} card cores: {j['name']} takes {n + extra} cores, {extra} more than it declared", flush=True)
    return fc[:n + extra]


CLIENT_MAX = 2   # 13:40 (the coordinator): a shared client takes up to 2 cores from free cores and fillers, and keeps 1 only when a
# non-filler job needs the core (the boost and unboost of card jobs). Card use follows client cores (two clients: 31% on 1 core
# each, 70% on 2 each), and a core on the card path plays many more games than a core on the CPU path.
CLIENT_CORES = int(os.environ.get('G2048_Q_CLIENTCORES', 1))   # cores of a shared-weight card client, no card boost (2026-11-23, the
# coordinator's trial: two clients on 2 cores each kept the card at 96%; on 1 core each at 72.6% (2-minute mean, 08:56), under the
# 90% bar, so 2 it was). 10:15: back to 1. The 96% was a 1-minute peak: over 08:56 to 10:07 (428 samples, the architecture agent)
# two clients averaged 64 to 66%, so 1 core a client is no worse, and the third-client gate adds clients instead. 0 = as declared.
def client_cores(jobs):
    """the daemon, every plan: a --gshared client holds at most CLIENT_CORES cores; queued ones are set to it, running ones
    give the rest back (their thread count stays what it was at the start)"""
    if not CLIENT_CORES: return
    for x in jobs:
        if not x.get('gshared') or x['state'] not in ('queued', 'running'): continue
        x.setdefault('cores_decl', x['cores'])
        x['cores'] = min(x['cores_decl'], CLIENT_CORES)   # regrow gives a running client its cores back up to this
        if x['state'] == 'running' and len(x['corelist']) > CLIENT_MAX:
            back = x['corelist'][CLIENT_MAX:]; x['corelist'] = x['corelist'][:CLIENT_MAX]; x['boost'] = max(0, CLIENT_MAX - x['cores'])
            x['cpus'] = job_cpus(x); repin(x, log=False)
            print(f"{time.strftime('%m-%d %H:%M:%S')} client cores: {x['name']} gives cores {back} back and keeps {x['corelist']} (shared clients run on at most {CLIENT_MAX})", flush=True)
    # a running client on fewer than CLIENT_MAX cores grows: free cores first, then cores of fillers; never while a job that is
    # not a filler waits for cores (it would take them back at once)
    if any(x['state'] == 'queued' and (not x.get('filler') or card_filler(x)) and (x.get('wait') or '').startswith('cores') for x in jobs): return   # 10:52: nor while a card filler waits for a core
    if any(x['state'] == 'running' and x.get('paused') and card_filler(x) for x in jobs): return   # 12:38: nor while a card filler is paused (12:3x: a freed core went to a client's second core, not to the paused filler)
    # 10:48: a paused client does not grow, and a card filler is never paused to grow another client (10:44:54: the F512
    # basegen filler was resumed on core 0, then paused to give core 0 to itself, and the card fell to two clients)
    for x in sorted((x for x in jobs if x.get('gshared') and x['state'] == 'running' and x['corelist'] and not x.get('requeue') and not x.get('paused')), key=lambda x: (len(x['corelist']), -x['value'])):
        if len(x['corelist']) >= CLIENT_MAX: continue
        if not free_cores(jobs) and not pause_fillers(1, jobs, f"{x['name']} (client cores)"): break
        fc = free_cores(jobs)
        if not fc: break
        x['corelist'] = sorted(x['corelist'] + fc[:1]); x['boost'] = x.get('boost', 0) + 1
        x['cpus'] = job_cpus(x); repin(x, log=False)
        print(f"{time.strftime('%m-%d %H:%M:%S')} client cores: {x['name']} takes core {fc[0]} and holds {x['corelist']}", flush=True)


CARD_HALF_H = 6.0   # half-life of past card use in the fair share (2026-11-22, after Slurm's PriorityDecayHalfLife; was a 12 h window)
def card_hours(jobs):
    """decayed hours of card time per role: each second of card use weighs 2^(-age / CARD_HALF_H), so old use fades
    smoothly instead of falling off a window's edge (jobs with CARD_MIN_GPU MiB or more, fillers left out)"""
    import math
    t = now(); H = CARD_HALF_H * 3600; h = {}
    for x in jobs:
        if cardmib(x) < CARD_MIN_GPU or x.get('filler') or not x.get('started'): continue
        e = x.get('ended') or (t if x['state'] == 'running' else x['started']); s0 = x['started']
        if e <= s0 or t - e > 8 * H: continue
        w = H / math.log(2) * (2 ** (-(t - e) / H) - 2 ** (-(t - s0) / H)) / 3600   # the integral of the weight over [s0, e]
        h[x.get('kind')] = h.get(x.get('kind'), 0.0) + w
    return h


def gather_cores(j, jobs):
    """2026-11-26 02:20: cores for a waiting job from paused fillers and card boosts together (each alone may be too few, and
    pause_fillers and unboost give nothing then: a 7-core job beside a 1-core filler and a boosted card client never started).
    True when enough cores are free afterwards"""
    need = j['cores'] - len(free_cores(jobs))
    fc = sum(len(x['corelist']) for x in jobs if x['state'] == 'running' and x.get('filler') and not x.get('paused') and not x.get('nopause') and not x.get('stopped') and x['corelist'] and x.get('unit') and not x.get('external') and not card_filler(x))
    bc = sum(max(0, min(x['boost'], len(x['corelist']) - max(1, x.get('cores', 1)))) for x in jobs if x['state'] == 'running' and x.get('boost'))   # as unboost gives
    if need <= 0 or not fc or not bc or fc + bc < need: return False
    if not pause_fillers(min(fc, need), jobs, j['name']): return False
    return unboost(j['cores'], jobs, j['name'])
def unboost(need, jobs, why):
    """give back the extra card cores of running GPU jobs (most extra first) until need cores are free. True then. Gives
    nothing when all the extra cores would not be enough (a partial give-back would leave a core idle)"""
    if len(free_cores(jobs)) + sum(x['boost'] for x in jobs if x['state'] == 'running' and x.get('boost')) < need: return False
    for x in sorted((x for x in jobs if x['state'] == 'running' and x.get('boost')), key=lambda x: -x['boost']):
        if len(free_cores(jobs)) >= need: break
        # 23:15: never under the job's own cores (a stale boost of 1, kept through a requeue at 14:46, took the only core of
        # speed_1123_105935 at 23:08, and the empty cpu list made every plan fail for 4 minutes)
        k = min(x['boost'], need - len(free_cores(jobs)), len(x['corelist']) - max(1, x.get('cores', 1)))
        if k <= 0: x['boost'] = max(0, len(x['corelist']) - max(1, x.get('cores', 1))); continue
        back = x['corelist'][-k:]; x['corelist'] = x['corelist'][:-k]; x['boost'] -= k
        x['cpus'] = job_cpus(x); repin(x, log=False)
        print(f"{time.strftime('%m-%d %H:%M:%S')} card cores back: {x['name']} gives cores {back} to {why} and keeps {x['corelist']}", flush=True)
    return len(free_cores(jobs)) >= need


# 2026-11-25 22:25 (ideas round, scheduling BEST: straggler release). A job that runs several worker processes side by side
# (cross/run.sh, rec_empty_run.sh: "for w in ...; do ... & done; wait") keeps all its cores when its first workers end. Seen
# 22:10: tech_1125_141523 (--timed, 4 cores) ran one of its two games after worker 0 ended at 21:50, 3.2 of 8 threads busy,
# while 8 jobs waited for cores. wk_sample counts busy worker processes; straggle_tick logs (log only, STRAGGLE_ACT False) the
# cores such a job would give back: each worker left keeps the share of cores it started with, so a --timed job keeps the
# density its timing was set at. set --shrink N gives the cores back by hand now.
WK_EVERY, WK_HOLD, WK_DROP, STRAGGLE_ACT = 30.0, 300.0, 600.0, False
def wk_sample(j, t):
    """busy worker processes of a running job (a process that used half a thread or more since the last sample). 'wk_max' is
    the largest count that held WK_HOLD s, 'wk_cores' its cores then"""
    if t - j.get('_pc_t', 0.0) < WK_EVERY: return
    pc = {}
    for p in job_pids(j):
        try: f = open(f'/proc/{p}/stat').read().rsplit(')', 1)[1].split(); pc[str(p)] = (int(f[11]) + int(f[12])) / os.sysconf('SC_CLK_TCK')
        except (OSError, IndexError, ValueError): pass
    last = j.get('_pc') or {}; dt = t - j.get('_pc_t', t); j['_pc'] = pc; j['_pc_t'] = t
    if not last or dt <= 0: return
    busy = sum(1 for p, c in pc.items() if p in last and (c - last[p]) / dt >= 0.5)
    h = [e for e in j.get('wk_h', []) if t - e[0] <= WK_DROP] + [[t, busy]]; j['wk_h'] = h
    if t - h[0][0] >= WK_HOLD - WK_EVERY:
        held = min(b for ts, b in h if t - ts <= WK_HOLD)
        if held > j.get('wk_max', 0): j['wk_max'] = held; j['wk_cores'] = len(j['corelist'])
def straggle_tick(jobs):
    if not any(x['state'] == 'queued' and (x.get('wait') or '').startswith('cores') for x in jobs): return
    t = now()
    for x in jobs:
        if x['state'] != 'running' or x.get('fullroom') or x.get('quiet') or x.get('short') or x.get('low') or x.get('filler') or x.get('external') or x.get('parked'): continue
        h = x.get('wk_h') or []; w = x.get('wk_max', 0); c = x.get('wk_cores', 0)
        if w < 2 or c < 2 or not h or t - h[0][0] < WK_DROP - 2 * WK_EVERY: continue
        r = max(b for _, b in h)
        k = max(1, -(-c * r // w))
        if r >= w or k >= len(x['corelist']) or x.get('strag_k') == k: continue
        x['strag_k'] = k
        print(f"{time.strftime('%m-%d %H:%M:%S')} straggler{'' if STRAGGLE_ACT else ' (log only)'}: {x['name']} runs at most {r} of its {w} workers for {WK_DROP / 60:.0f} min; it {'gives' if STRAGGLE_ACT else 'would give'} back {len(x['corelist']) - k} of its {len(x['corelist'])} cores", flush=True)
        if STRAGGLE_ACT: shrink(x, k)
def shrink(x, k):
    give = sorted(x['corelist'])[k:]; x['corelist'] = sorted(x['corelist'])[:k]; x['cores'] = k; x['cpus'] = job_cpus(x)
    print(f"{time.strftime('%m-%d %H:%M:%S')} shrink: {x['name']} gives cores {give} back and keeps {x['corelist']}", flush=True); repin(x)
def regrow(jobs, first=False):
    """free cores go back to the running jobs that hold fewer than they declared (they gave cores to a claim), parked jobs
    first. Only when no queued job waits for cores.
    first=True (cand73, called before the start loop): a CPU job that gave cores takes free cores back before the queued jobs
    of its own value or less. A queued job of higher value that waits for cores still goes before it. Seen 18:04 to 18:10:
    the u8x solve stayed on 2 of its 4 cores while four small jobs waited for cores, and would have until the queue was empty."""
    wq = [x for x in jobs if x['state'] == 'queued' and (x.get('wait') or '').startswith('cores') and not x.get('filler')]
    if not first and any(x['state'] == 'queued' and (x.get('wait') or '').startswith('cores') for x in jobs): return
    for x in sorted((x for x in jobs if x['state'] == 'running' and not (x.get('short') or x.get('quiet') or x.get('low') or x.get('external') or x.get('filler'))), key=lambda x: (not x.get('parked'), -x['value'], x['started'])):
        if first and (x.get('idle_cpus') or x.get('gshared') or x.get('gpu') or x.get('paused') or x.get('requeue') or any(eff_value(q) > eff_value(x) for q in wq)): continue
        want = x['cores'] - len(x['corelist']) - (len(x['lent']['cores']) if x.get('lent') else 0); fc = free_cores(jobs)
        if want <= 0 or not fc: continue
        got = fc[:want]; x['corelist'] = sorted(x['corelist'] + got); x['cpus'] = job_cpus(x); x.pop('parked', None)
        # 2026-11-26 21:30: a card client that runs as a guest (idle_cpus, no core of its own) takes the core and stops being a
        # guest. Seen 21:26:08: speed_1126_212149 moved to core 6 here and kept idle_cpus [5], so the status showed it on cpu 5,
        # its own core's threads counted as guest threads, and share_tick could move it again
        if x.pop('idle_cpus', None) is not None:
            print(f"{time.strftime('%m-%d %H:%M:%S')} share: {x['name']} moves from a guest thread to core {got}", flush=True); repin(x); continue
        print(f"{time.strftime('%m-%d %H:%M:%S')} claim ends: {x['name']} has cores {got} back and holds {x['corelist']}", flush=True); repin(x)


def lend(j, jobs, held):
    """cores for the queued job j, which has none to start on: taken from the running jobs of the role that holds the most
    (the youngest job first). True when enough cores are free afterwards."""
    need = j['cores'] - len(free_cores(jobs))
    if need <= 0: return True
    can = lambda x: 0 if (x.get('short') or x.get('quiet') or x.get('gpu') or x.get('timed') or x.get('lent') or x.get('parked') or x.get('filler') or x.get('kind') == j.get('kind')) else (1 if len(x['corelist']) == 2 else len(x['corelist']) // 3)
    # 18:44: never a --fullroom job (the union) or a job of higher value
    # cand73: a lender of strictly lower value, or any lender when the borrower is predicted to end within LOAN_SHORT s (a short
    # read of an agent does not starve behind long solves, and a long job of equal value no longer takes a solve's cores)
    lenders = sorted((x for x in jobs if x['state'] == 'running' and can(x) > 0 and not x.get('fullroom') and (eff_value(x) < eff_value(j) or (eff_value(x) <= eff_value(j) + LOAN_SPAN and est_wall(j) is not None and est_wall(j) <= LOAN_SHORT))), key=lambda x: (-held.get(x.get('kind'), 0), -x['started']))
    plan = []
    for x in lenders:
        n = min(need, can(x)); plan.append((x, n)); need -= n
        if need <= 0: break
    if need > 0: return False
    for x, n in plan:
        give = sorted(x['corelist'])[-n:]; x['corelist'] = [c for c in x['corelist'] if c not in give]; x['cpus'] = job_cpus(x)
        x['lent'] = {'to': j['id'], 'cores': give, 'since': now()}
        print(f"{time.strftime('%m-%d %H:%M:%S')} loan: {x['name']} lends cores {give} to {j['name']} (its role {j.get('kind')} held no core for {now() - j['added']:.0f} s)", flush=True)
        repin(x)
    return True


def give_back(j, jobs):
    """job j has ended (j = None: any borrower that no longer runs, however it ended): the cores it borrowed go back to
    their lenders that still run"""
    running = {x['id'] for x in jobs if x['state'] == 'running'}
    for x in jobs:
        l = x.get('lent')
        if l and (l['to'] == j['id'] if j else l['to'] not in running):
            del x['lent']
            if x['state'] == 'running':
                x['corelist'] = sorted(x['corelist'] + l['cores']); x['cpus'] = job_cpus(x)
                print(f"{time.strftime('%m-%d %H:%M:%S')} loan ends: {x['name']} has cores {l['cores']} back after {now() - l['since']:.0f} s", flush=True)
                repin(x)


def scope_ctl(x, verb):
    """systemctl --user freeze|thaw on the scope of job x; True when systemd accepted it"""
    try: return subprocess.run(['systemctl', '--user', verb, x['unit'] + '.scope'], capture_output=True, timeout=15).returncode == 0
    except Exception: return False


# 2026-11-24 09:52 (card at 30 to 60% from 09:32: the FLIGHT 512 basegen filler, the coordinator's fourth card client, was
# frozen at 09:31:56 for the cores of a CPU job and held its card slot idle for 17 min): a filler that is a card client is
# paused only for a card job (card=True). For CPU jobs it is not a victim, and it resumes before CPU jobs that wait for cores.
def card_filler(x): return bool(x.get('filler') and x.get('gshared') and x.get('gpu', 0) > 0)
def card_client(x): return bool(x.get('gshared') and x.get('gpu', 0) > 0)   # 19:50: a filler or not
def pause_fillers(n, jobs, why, card=False):
    """free n cores by pausing running fillers, newest first. Only when the fillers can free all n; returns True then"""
    # nopause: a filler under a measurement (runs/sched/d8pair.py) is not paused for cores; the low-memory guard still pauses it
    vict = sorted((x for x in jobs if x['state'] == 'running' and x.get('filler') and not x.get('paused') and not x.get('nopause') and not x.get('stopped') and x['corelist'] and x.get('unit') and not x.get('external') and (card or not card_filler(x))), key=lambda x: -x.get('started', 0))
    take, got = [], 0
    for x in vict:
        if got >= n: break
        take.append(x); got += len(x['corelist'])
    if got < n: return False
    for x in take:
        if is_d4(x): requeue_d4(x, jobs, why); continue   # 23:30: a d4 filler is stopped, not frozen, so its memory comes back
        if not scope_ctl(x, 'freeze'):
            print(f"{time.strftime('%m-%d %H:%M:%S')} WARNING: the filler {x['name']} could not be paused (systemctl freeze failed)", flush=True); continue
        x['paused'] = now(); x['pcores'] = x['corelist']; x['corelist'] = []
        print(f"{time.strftime('%m-%d %H:%M:%S')} pause filler {x['name']}: cores {x['pcores']} go to {why}", flush=True)
    return True


def resume_fillers(jobs, card_only=False):
    """paused fillers go on (oldest first) on free cores, when no job that is not a filler waits for cores or holds fewer
    than it declared"""
    if mem_avail_gb() < LOW_MEM + 2: return   # guard (2): fillers paused for memory wait for some room
    cpu_wait = any(x['state'] == 'queued' and not x.get('filler') and (x.get('wait') or '').startswith('cores') for x in jobs) or any(shrunk(x) for x in jobs)
    for x in sorted((x for x in jobs if x['state'] == 'running' and x.get('paused') and not x.get('stopped') and (card_filler(x) or not (cpu_wait or card_only))), key=lambda x: (not card_filler(x), x.get('started', 0))):
        if card_filler(x) and not x['corelist'] and len(free_cores(jobs)) < x['cores']: unboost(x['cores'], jobs, f"{x['name']} (a paused card client)")   # 12:38
        fc = free_cores(jobs)
        if x['corelist']: fc = list(x['corelist'])   # 10:49: a paused filler that holds cores (the 10:44:54 self-pause) is thawed on them
        if len(fc) < x['cores']: break
        x['corelist'] = sorted(fc[:x['cores']]); x['cpus'] = job_cpus(x); repin(x, log=False)
        if not scope_ctl(x, 'thaw'): print(f"{time.strftime('%m-%d %H:%M:%S')} WARNING: the filler {x['name']} could not be resumed (systemctl thaw failed): tried again at the next plan", flush=True); x['corelist'] = []; continue
        print(f"{time.strftime('%m-%d %H:%M:%S')} resume filler {x['name']} on cores {x['corelist']} after {hms(now() - x['paused'])} paused", flush=True)
        x.pop('paused', None); x.pop('pcores', None)


def shrunk(x):
    """a running job that is not a filler and holds fewer cores than it declared because it gave them to a claim"""
    return (x['state'] == 'running' and not x.get('filler') and not (x.get('short') or x.get('quiet') or x.get('low') or x.get('external'))
            and len(x['corelist']) + (len(x['lent']['cores']) if x.get('lent') else 0) < x['cores'])


def fillers_give_back(jobs):
    """a job that gave cores to a claim gets them back from paused fillers first (seen 2026-11-21 13:18: a parked real run
    stayed on one shared core beside two d8 fillers while a new job took the freed cores)"""
    for x in sorted((x for x in jobs if shrunk(x)), key=lambda x: (not x.get('parked'), -x['value'], x['started'])):
        want = x['cores'] - len(x['corelist']) - (len(x['lent']['cores']) if x.get('lent') else 0)
        if len(free_cores(jobs)) < want and not pause_fillers(want - len(free_cores(jobs)), jobs, f"{x['name']} (it gave its cores to a claim)"): continue
        got = free_cores(jobs)[:want]; x['corelist'] = sorted(x['corelist'] + got); x['cpus'] = job_cpus(x); x.pop('parked', None)
        print(f"{time.strftime('%m-%d %H:%M:%S')} claim ends: {x['name']} has cores {got} back and holds {x['corelist']}", flush=True); repin(x)


# 14:08: the hold is back to the whole wait of the waiter (the 14:05 reason test let filler 091836 restart at once, and
# math_1124_140341 stopped it five times in 30 s), and 300 s, so a waiter held for long by a reserve releases the card soon
YHOLD = 300.0
YHOLD_RUN = 3600.0   # 20:10: the longest a yielded filler waits for the running job's peak to settle
# 13:20: a card filler gives its memory only to a job of value CARD_YIELD_V or more (the line of the coordinator's 12:33 share
# rule). 13:09 to 13:16 value-50 CPU jobs of 2 to 4 min stopped the card fillers five times, and each restart cost the
# card minutes (server reload, games from the start of a chunk); the card read 2 to 23%. Value-50 jobs wait for memory.
CARD_YIELD_V = 55.0
def yield_helps(j, jobs):
    """2026-11-25 20:20 (the coordinator: 20:12:21 the basegen card filler speed_1125_155423 was stopped for math_1125_185515,
    "lacks 0.0 GB under the heavy guard", but that job needs 4 cores and 1 or 2 were free, so the card idled for the yield hold
    and nothing started): a filler yields (heavy guard, memory or GPU) only when the waiter would also have its cores, or its
    threads, with what the fillers give back. Cores: the free ones, those of running fillers (a stop or a pause frees them),
    and what claim() would take for it in this plan (a GPU job at once, a role under its floor after CLAIM_AFTER, the
    reserved head)."""
    if j.get('short') or j.get('quiet') or j.get('host') or j.get('idle_cpus') or card_client(j): return True
    fill = [x for x in jobs if x['state'] == 'running' and x.get('filler') and not x.get('nopause') and not x.get('stopped') and x.get('unit') and not x.get('external')]
    if j.get('low'):
        if j.get('oncpu'): return True
        return len(set(low_cpus(j, jobs)) | {c for x in fill if x.get('idle_cpus') for c in x.get('cpus', [])}) >= j['cores']
    can = len(free_cores(jobs)) + sum(len(x['corelist']) for x in fill if not x.get('paused'))
    if can >= j['cores']: return True
    k = j.get('kind'); held = held_cores(jobs); fneed = j['cores'] - len(free_cores(jobs))
    if j['gpu'] or (fneed <= FLOOR.get(k, 0) - held.get(k, 0) and now() - j['added'] > CLAIM_AFTER) or (j.get('reserve') and reserved_head(jobs) is j and now() - j['added'] > CLAIM_AFTER):
        need, _, _ = claim_plan(j, jobs)
        if need - sum(len(x['corelist']) for x in fill if not x.get('paused')) <= 0: return True
    return False
def evict_fillers(j, jobs, gpu=False):
    """job j (not a filler) waits for memory (or the GPU): stop the running fillers that yield (newest first) and put
    them back in the queue, as far as that makes room"""
    # 13:10: for the GPU only when its memory and the heavy guard let it start (speed_1124_125758, 9 GB, stopped the card
    # filler 20 times for the card while the heavy guard held it)
    if gpu and (mem_left(jobs, [j]) < low_for(j, jobs) or heavy_block(j, jobs)): return False
    # 14:08: never while a reserved start window holds the waiter (14:01:40 tech_1124_140135, value 50, took the card from
    # filler 091836 and then waited on the reserve of a value-58 job; the card read 0%)
    if reserve_gate(j, jobs): return False
    # 2026-11-24 20:45: never for a waiter that cannot have its cores (free ones, or those of fillers that pause). Seen 20:41:31:
    # data_1124_203055 (2 cores, none free until the union ends) stopped the basegen client for memory, and the card fell idle
    # 2026-11-25 20:20: the same test for every yield, cores claim() would take included (yield_helps)
    if not yield_helps(j, jobs): return False
    # 13:12: CPU fillers first, then card fillers with the most real memory first, so one stop is enough more often (13:09:47
    # a 3 GB math job of 15 s stopped both card fillers, the newest first, and the card fell to 2%)
    vict = sorted((x for x in jobs if x['state'] == 'running' and x.get('filler') and x.get('yields') and not x.get('requeue') and x.get('unit') and (not gpu or gpu_held(x) > 0)
                   and (gpu or not card_filler(x) or eff_value(j) >= CARD_YIELD_V)), key=lambda x: (gpu or card_filler(x), -x.get('rmem', x.get('mem', 0.0)) if not gpu else -x.get('started', 0)))
    if not vict: return False
    # 14:08: for memory, only when stopping them all lets the waiter pass
    # 2026-11-24 20:05: a stop frees the filler's real memory and the growth room mem_left counts for it. Seen 20:04: the basegen
    # client, 3 minutes old at 1.3 GB real and growing to 3.7, was not stopped for Lean's math_1124_193553 because 1.3 alone fell short
    if not gpu and mem_left(jobs, [j]) + sum(x.get('rmem', x.get('mem', 0.0)) + room_total([x], growth_room, [j]) for x in vict) < low_for(j, jobs): return False
    if not gpu and stops_in_flight(jobs): return False   # 15:45: as in heavy_make_room
    for x in vict:
        x['requeue'] = True
        if x.get('paused'): scope_ctl(x, 'thaw')
        subprocess.run(['systemctl', '--user', 'stop', '--no-block', x['unit'] + '.scope'], capture_output=True, timeout=30)
        x['yhold'] = (j['id'], now())
        print(f"{time.strftime('%m-%d %H:%M:%S')} filler {x['name']} is stopped and goes back to the queue: {j['name']} waits for {'the GPU' if gpu else 'memory'}", flush=True)
        if gpu or mem_left(jobs, [j]) + sum(y.get('rmem', y.get('mem', 0)) for y in vict if y.get('requeue')) >= low_for(j, jobs): break
    return True

# 2026-11-24 10:55 (the coordinator: the A solve goes first when it fits, and card fillers fill the card otherwise): a heavy
# job held by the heavy guard stops the yielding fillers (newest first) when their real memory is what it lacks. Only when
# stopping them all would let it pass, so no filler is stopped for nothing.
def stops_in_flight(jobs):
    """15:45: fillers stopped in this plan or the last whose scopes have not ended; their memory is about to come free"""
    return any(x['state'] == 'running' and x.get('filler') and x.get('requeue') for x in jobs)
def heavy_make_room(j, jobs):
    # 15:45: wait for stops already sent to land (15:41:31 two card filler stops left math_1124_154130 "lacking 0.2 GB" while
    # their scopes were still ending, so a third card filler was stopped; it started again 4 s later on a share)
    if stops_in_flight(jobs): return False
    if not yield_helps(j, jobs): return False   # 2026-11-25 20:20: math_1125_185515 (4 cores, 1 or 2 free) at 20:12:21
    # 17:50: CPU fillers first (as evict_fillers), then card fillers, newest first in each
    # 17:52: a job with --early keeps the card fillers: their presence is what lets it count at its early GB (stopping them
    # would raise its need back to its declaration and the stops would repeat)
    vict = sorted((x for x in jobs if x['state'] == 'running' and x.get('filler') and x.get('yields') and not x.get('requeue') and x.get('unit') and (not card_filler(x) or (eff_value(j) >= CARD_YIELD_V and not j.get('early')))), key=lambda x: (card_filler(x), -x.get('started', 0)))
    m = lambda x: x.get('rmem', x.get('mem', 0.0))
    lack = max(HEAVY_MARGIN - decl_left(jobs, [j]), low_for(j, jobs) - mem_left(jobs, [j]))
    if not vict or lack <= 0 or sum(m(x) for x in vict) < lack: return False
    got = 0.0
    for x in vict:
        x['requeue'] = True
        if x.get('paused'): scope_ctl(x, 'thaw')
        subprocess.run(['systemctl', '--user', 'stop', '--no-block', x['unit'] + '.scope'], capture_output=True, timeout=30)
        x['yhold'] = (j['id'], now())
        print(f"{time.strftime('%m-%d %H:%M:%S')} filler {x['name']} is stopped and goes back to the queue: {j['name']} lacks {lack:.1f} GB under the heavy guard", flush=True)
        got += m(x)
        if got >= lack: break
    return True

DECL_YOUNG = 600.0   # a running job younger than this counts its full cap in decl_left (the coordinator, 2026-11-22 23:05)
DECL_OLD, DECL_OLDM, DECL_OLDF = 1800.0, 0.5, 0.1   # 2026-11-23 15:35 (the coordinator): up 30 min or more, a job counts at its real peak plus max(0.5 GB, 10% of it)
MEM_CRIT = float(os.environ.get('G2048_Q_MEMCRIT', 3.0))   # real available memory under this: the newest non-filler heavy job is stopped and requeued
# 2026-11-23 23:25, learned declarations (after Tsafrir, Etsion and Feitelson 2007: schedulers do better on predicted than
# on user-given needs). A job whose script, role and cap have run LEARN_N times or more, all ending with code 0 and with real
# peaks measured, counts in the start tests at LEARN_F x the largest of those peaks + LEARN_M GB, never above its cap.
# The cap (MemoryMax) stays as declared, so a wrong guess costs the job a stop at its cap, not the machine. Jobs that
# declare a shared part are left out (their real peak may or may not hold the shared copy).
LEARN_N, LEARN_F, LEARN_M, LEARN_EVERY = 4, 1.15, 0.3, 300.0
_learn = {'t': 0.0, 'm': {}}
def mem_key(j):
    import re
    c = ' '.join(j.get('cmd') or [])
    t = [x.strip('"\'') for x in c.split() if re.search(r'\.(sh|py)["\']?$', x)]
    return f"{j.get('kind')}|{t[-1] if t else (j.get('cmd') or ['?'])[0]}|{j['ram']:g}"
def ended_unread(r):
    """2026-11-27 01:25 (cand69, the coordinator after the exit-code audit): a row that does not describe a whole run. A job
    stopped by the planner (note 'stopped for ...') ended early, and a job whose code the daemon could not read (code None,
    end line 'exit code unknown') may have failed. Before cand68 both were written as exit 0. The runtime table and the
    learned memory table skip them."""
    n = r.get('note') or ''
    return r.get('code') is None or n.startswith('stopped for') or n.startswith('(no status file')
def learned_table(jobs):
    if now() - _learn['t'] < LEARN_EVERY: return _learn['m']
    m = {}
    for x in jobs:
        if x['state'] == 'done' and 'rpeak' in x and not x.get('shared') and not x.get('gshared') and not ended_unread(x): m.setdefault(mem_key(x), []).append((x.get('code'), x['rpeak']))
    try:
        for l in open(Q + '/ledger.jsonl'):
            if '"rpeak_gb"' not in l: continue
            try: r = json.loads(l)
            except ValueError: continue
            if r.get('mkey') and not ended_unread(r): m.setdefault(r['mkey'], []).append((r.get('code'), r['rpeak_gb']))
    except OSError: pass
    _learn['m'] = {k: max(p for _, p in v) for k, v in m.items() if len(v) >= LEARN_N and all(c == 0 for c, _ in v[-LEARN_N:])}
    _learn['t'] = now(); return _learn['m']
# 2026-11-27 (cand72, the new scheduling agent). Measured on runs/q/util.jsonl (8,223 minutes, 11-21 to 11-27): a job waited on a
# memory rule in 87% of the minutes with 14.5 GB available (median); available memory was under 4 GB in 7 minutes. Ledger, 645
# finished jobs: the real peak is 0.27 to 0.54 of the declaration (median by size class), 0.60 to 0.84 at the 90th centile.
# (1) A plain CPU job of HEAVY GB or less whose command has no learned size counts at the 90th centile of peak over
#     declaration of its size class (ledger rows of 60 s or more with exit 0, the last 300), not at its declaration.
# (2) Its plan floor is PLAN_LOW (3 GB left in the formula), not LOW_MEM (4). The real guards stay: no start under LOW_MEM GB
#     really available, the critical stop under MEM_CRIT.
# (3) A job that started only because of (1) or (2) is tagged `relaxed`. Under RELAX_STOP GB really available the newest
#     relaxed job is stopped and requeued (relax_brake), before any heavy job, and no relaxed start for RELAX_HOLD s.
# Replay on the week's memory waits: a 2 GB job is admitted in 82% of those minutes (56% before), a 4 GB job in 52% (20%).
PLAN_LOW = float(os.environ.get('G2048_Q_PLANLOW', 3.0))
CLASS_ON = os.environ.get('G2048_Q_CLASS', '1') == '1'
CLASS_N, CLASS_MIN, RELAX_STOP, RELAX_HOLD = 30, 0.5, 3.5, 600.0
_STRICT, _relax_hold = [False], [0.0]
_class = {'t': 0.0, 'q': {}}
def size_class(ram): return 2 if ram <= 2 else 4
def class_q(ram):
    """the 90th centile of real peak over declared memory among finished CPU jobs of this size class, 1.0 without CLASS_N rows"""
    if now() - _class['t'] > LEARN_EVERY or not _class['t']:
        R = {}
        try:
            for l in open(Q + '/ledger.jsonl'):
                if '"rpeak_gb"' not in l: continue
                try: r = json.loads(l)
                except ValueError: continue
                if r.get('gkey') or r.get('code') != 0 or not r.get('ram') or r['ram'] > HEAVY or r.get('wall_s', 0) < 60 or ended_unread(r): continue
                pk = min(r['rpeak_gb'], r['peak_gb']) if r.get('peak_gb') else r['rpeak_gb']
                R.setdefault(size_class(r['ram']), []).append(pk / r['ram'])
        except OSError: pass
        _class['q'] = {k: min(1.0, max(CLASS_MIN, sorted(v[-300:])[int(0.9 * len(v[-300:]))])) for k, v in R.items() if len(v) >= CLASS_N}
        _class['t'] = now()
    return _class['q'].get(size_class(ram), 1.0)
def relax_ok(x):
    """the class size and the lower plan floor apply: a plain CPU job of HEAVY GB or less, outside the strict test and the hold"""
    return bool(CLASS_ON and not _STRICT[0] and x['ram'] <= HEAVY and x.get('lowmem') is None and now() >= _relax_hold[0]
                and not (x.get('shared') or x.get('gshared') or x.get('gpu') or x.get('filler') or x.get('fullroom') or x.get('short') or x.get('quiet') or x.get('low')))
def strict_fails(j, jobs):
    """True when job j would wait on memory under the rule of before cand72 (its declaration, LOW_MEM left)"""
    _STRICT[0] = True
    try: return mem_left(jobs, [j]) < low_for(j, jobs)
    finally: _STRICT[0] = False
def relax_brake(jobs):
    """under RELAX_STOP GB really available: stop and requeue the newest running job that started under the relaxed test"""
    if mem_avail_gb() >= RELAX_STOP or any(now() - x.get('crit_t', 0) < 60 for x in jobs): return False
    # cand74: the relaxed job of lowest value first, then the newest
    if not any(x['state'] == 'running' and x.get('relaxed') and not x.get('requeue') for x in jobs): return False
    # cand77: the running job of lowest value that holds 0.5 GB or more (then the newest), whether it is tagged or not
    x = min((x for x in jobs if x['state'] == 'running' and not x.get('requeue') and not x.get('external') and x.get('pid') and not (x.get('filler') or x.get('fullroom') or x.get('short') or x.get('quiet')) and x.get('rmem', x.get('mem', 0.0)) >= 0.5),
            key=lambda x: (eff_value(x), -x.get('started', 0)), default=None)
    if x is None: return False
    pids = job_pids(x)
    if not pids: return False
    x['requeue'] = True; x['crit_t'] = now(); _relax_hold[0] = now() + RELAX_HOLD
    for p in pids:
        try: os.kill(p, signal.SIGTERM)
        except OSError: pass
    print(f"{time.strftime('%m-%d %H:%M:%S')} relax brake: {mem_avail_gb():.1f} GB available, under {RELAX_STOP:g}: {x['name']} (newest job started under the relaxed memory test, up {hms(now() - x.get('started', now()))}) is stopped and goes back to the queue (value {x['value']:g}, the lowest that runs); no relaxed start for {RELAX_HOLD / 60:.0f} min", flush=True)
    return True
def learned(x, jobs=None):
    """GB a job counts at in the start tests: its cap, or the learned figure when it is lower"""
    if x.get('shared') or x.get('gshared') or x.get('filler'): return x['ram']
    pk = (_learn['m'] if jobs is None else learned_table(jobs)).get(mem_key(x))
    if pk is None: return x['ram'] * class_q(x['ram']) if relax_ok(x) else x['ram']   # cand72: the class size
    return min(x['ram'], LEARN_F * pk + LEARN_M)
# 2026-11-23 23:40, EASY backfilling (Lifka 1995; Mu'alem and Feitelson 2001): the first job that waited AGE s for cores
# holds a reservation at its shadow time, the moment the running jobs' predicted ends free its cores (fillers count as free:
# they are paused for it). A later job may start before it when it is predicted to end before that moment. A prediction
# is the job's own --est SECONDS, or from the ledger: the same command (digit runs of 3 or more masked) and core count ran
# RT_N times or more with code 0, p90 at most 1.5 x p50 + 60 s, and the guess is RT_F x p90. No guess, no backfill.
RT_N, RT_F, RT_EVERY = 4, 1.2, 300.0
_rt = {'t': 0.0, 'm': {}}
def rt_key(x):
    import re
    return re.sub(r'\d{3,}', '#', (x['cmd'] if isinstance(x.get('cmd'), str) else ' '.join(x.get('cmd') or []))[:300]) + f"|{x['cores']}"
def runtime_table():
    if now() - _rt['t'] < RT_EVERY: return _rt['m']
    m = {}
    try:
        for l in open(Q + '/ledger.jsonl'):
            try: r = json.loads(l)
            except ValueError: continue
            if r.get('code') == 0 and r.get('wall_s') and not ended_unread(r): m.setdefault(rt_key(r), []).append(r['wall_s'])
    except OSError: pass
    out = {}
    for k, v in m.items():
        if len(v) < RT_N: continue
        v = sorted(v); p50, p90 = v[len(v) // 2], v[int(0.9 * (len(v) - 1))]
        if p90 <= 1.5 * p50 + 60: out[k] = RT_F * p90
    _rt['m'] = out; _rt['t'] = now(); return out
def est_wall(x):
    try: e = float(x.get('est') or 0)
    except (TypeError, ValueError): e = 0.0
    return e if e > 0 else runtime_table().get(rt_key(x))
def shadow_time(f, jobs):
    """the predicted time at which job f has its cores, or None when it cannot be told"""
    free = len(free_cores(jobs)) + sum(len(x['corelist']) for x in jobs if x['state'] == 'running' and x.get('filler') and not x.get('nopause'))
    if free >= f['cores']: return now()
    ends = []
    for x in jobs:
        if x['state'] != 'running' or x.get('filler') or x.get('short') or x.get('quiet') or x.get('low') or not x['corelist']: continue
        e = est_wall(x)
        if e is None: continue
        ends.append((max(now(), x['started'] + e), len(x['corelist'])))
    for t, n in sorted(ends):
        free += n
        if free >= f['cores']: return t
    return None
def backfill_ok(j, first, jobs):
    f = next((x for x in jobs if x['name'] == first), None); e = est_wall(j)
    if f is None or e is None: return False
    if (f.get('wait') or '').startswith('heavy:') and (j.get('low') or j.get('oncpu')): return True
    if (f.get('wait') or '').startswith('heavy:'):
        # 2026-11-26 02:20 (the coordinator: can a 7-core job get 7 cores while 1- and 2-core jobs backfill?): the head of the
        # heavy queue holds its cores while it waits on memory (heavy_reserve). A job may take cores beyond the head's, or end
        # before the head can start: both its core and its memory shadow are lower bounds of that start
        if len(free_cores(jobs)) - j['cores'] >= f['cores']: return True
        ts = [t for t in (shadow_time(f, jobs), mem_shadow(f, jobs)) if t is not None]
        return bool(ts) and now() + e <= max(ts)
    t = shadow_time(f, jobs)
    return t is not None and now() + e <= t
RESERVE_LACK, RESERVE_AHEAD = 2.0, 1800.0
def heavy_reserve(j, jobs):
    """2026-11-26 02:20: a heavy CPU head that waits on memory and is near to fit (it lacks at most RESERVE_LACK GB, or its
    memory shadow is at most RESERVE_AHEAD s away) holds its cores. Without it the small jobs took every core while the head
    waited on memory, and when its memory came it waited on cores, which a card client's memory then took back"""
    if j['gpu'] or j.get('filler') or j.get('low') or j.get('short') or j.get('quiet') or j['ram'] <= HEAVY or now() - j['added'] <= AGE: return False
    if heavy_lack(j, jobs) <= RESERVE_LACK: return True
    t = mem_shadow(j, jobs)
    return t is not None and t - now() <= RESERVE_AHEAD
def decl_room(x):
    """GB a running job may still take in decl_left. Up DECL_YOUNG s or more: min(cap, max(1.3 x measured peak, peak + 1))
    less its present memory, both real (the read cache left out). Younger: its cap less its present memory."""
    cur = x.get('rmem', x.get('mem', 0.0))
    if now() - x.get('started', now()) < DECL_YOUNG: return max(0.0, learned(x) - cur)
    pk = max(x.get('rpeak', x.get('peak', 0.0)), cur)
    if now() - x.get('started', now()) >= DECL_OLD: return max(0.0, min(x['ram'], pk + max(DECL_OLDM, DECL_OLDF * pk)) - cur)
    return max(0.0, min(x['ram'], max(1.3 * pk, pk + 1.0)) - cur)
def decl_left(jobs, extra=()):
    """GB of real free RAM left if every running non-filler job grew by decl_room and the jobs in `extra` took their
    declared memory (a shared network held counts once). 2026-11-22 20:30 at the caps; since 23:05 at measured peaks
    with the guard of decl_room (the coordinator)"""
    room = room_total(jobs, decl_room, extra)
    return mem_left(jobs, extra) + room_total(jobs, growth_room, extra) - room
# 2026-11-24 10:45 (the coordinator's 10:40: the A solve data_1124_052716, 10 GB, value 59, held five smaller heavy jobs behind
# it for hours while it could not fit): EASY backfill on memory. The head's shadow time is when the running jobs with an
# estimate have ended and freed enough (their real memory plus their declared room) for it to pass the guard. A lower heavy
# job with --est may pass the head when it ends before that time. When the estimates never free enough (the head waits on
# jobs without one: card clients, open-ended runs), a job of at most BACKFILL_CAP s may pass, so the head is delayed by at
# most that once it could fit. The guard itself (decl_left, mem_left) still tests the backfill job.
BACKFILL_CAP = 3600.0
def heavy_lack(H, jobs): return max(HEAVY_MARGIN - decl_left(jobs, [H]), low_for(H, jobs) - mem_left(jobs, [H]))
def mem_shadow(H, jobs):
    lack = heavy_lack(H, jobs)
    if lack <= 0: return now()
    ends = []
    for x in jobs:
        if x['state'] != 'running' or x.get('filler') or x.get('requeue'): continue
        e = est_wall(x)
        # 2026-11-26 02:20 (the coordinator: 02:05:52 net_1125_222954, 7 GB, 3000 s, value 62, passed the head data_1126_013253,
        # 10 GB, value 73): a job without an estimate was left out, so the head's shadow fell on the card client's end at 03:18
        # and a 3000 s job "ended before" it, while tech_1126_015842 (no estimate, 7 minutes old, 3 GB of room) could free the
        # head's lack at any time. Such a job now ends after as long again as it has run (at least SHADOW_MIN s from now)
        if e is None: e = max(2 * (now() - x['started']), now() - x['started'] + SHADOW_MIN)
        # 19:25: a --fullroom job is counted at its whole declaration (room_total), so its end frees that much (the union: 21, not 11)
        ends.append((max(now(), x['started'] + e), max(x['ram'], x.get('rmem', x.get('mem', 0.0))) if x.get('fullroom') else x.get('rmem', x.get('mem', 0.0)) + decl_room(x)))
    got = 0.0
    for t, g in sorted(ends):
        got += g
        if got >= lack: return t
    return None
SHADOW_MIN = 60.0
def heavy_backfill_ok(j, H, jobs):
    e = est_wall(j)
    if e is None: return False
    t = mem_shadow(H, jobs)
    if t is not None: return now() + e <= t
    # 2026-11-26 02:20: with the shadow unknown, one backfill of at most BACKFILL_CAP s at a time, so the head is delayed by at
    # most that once it could fit
    return e <= BACKFILL_CAP and not any(x['state'] == 'running' and x.get('hbf') == H['name'] for x in jobs)
def heavy_block(j, jobs):
    """guard (3). Since 2026-11-22 20:30 (the user lifted the count rule): up to HEAVY_PER_KIND heavy jobs on the CPU and
    as many on the card. Beside another heavy job, a heavy job starts only if declared memory fits the real free RAM with
    HEAVY_MARGIN GB to spare (decl_left). Card memory is checked apart (gpu_plan_free). The per-job caps and LOW_MEM stay.
    Before: one GPU heavy job beside one CPU heavy job (the coordinator, 2026-11-21 15:45). Returns None when job j may
    start, else the text of why it waits"""
    j.pop('hbf', None)
    if j['ram'] <= HEAVY: return None
    # 2026-11-24 19:25 (the coordinator: scale 2, math_1124_183036, starts as a --low job by 19:45 inside the union's early phase):
    # a job set --realmem 1 is tested on real memory only (mem_left and its floor), not on the declared sum. The declared sum
    # beside the union counts 2.8 GB for tech_1123_215103, which has used 0.2 GB for 19 h. card_mem_stop and emergency_stop
    # still guard the union.
    if j.get('realmem'): return None
    # 2026-11-23 15:45 (the coordinator: the value-57 and value-58 jobs start in value order): a CPU heavy job waits while a
    # CPU heavy job of higher value, ready to run, waits on this guard. Without it a lower-value job backfilled the second
    # heavy slot at 15:40 (speed_1123_152050, value 56) and the higher ones then waited on the count.
    if not j.get('gpu') and not j.get('filler'):
        names = {x['name']: x for x in jobs}
        for H in jobs:
            if H is j or H['state'] != 'queued' or H.get('filler') or H.get('gpu') or H['ram'] <= HEAVY or eff_value(H) <= eff_value(j): continue
            if not (H.get('wait') or '').startswith('heavy:') or not all(names.get(d, {}).get('state') == 'done' for d in H['after']): continue
            if heavy_backfill_ok(j, H, jobs): j['hbf'] = H['name']; continue   # 10:45: EASY for memory (below); 2026-11-26: named, logged at the start
            return f"heavy order: {H['name']} (value {H['value']:.0f}) waits on the heavy guard and goes first"
    hs = [x for x in jobs if x is not j and x['state'] == 'running' and not x.get('requeue') and x['ram'] > HEAVY]
    if not hs: return None
    same = [x for x in hs if bool(x.get('gpu')) == bool(j.get('gpu'))]
    grp = lambda x: ('k', x['gshared'][0]) if x.get('gshared') else ('j', x['id'])   # 2026-11-23: the clients of one shared-weight KEY count as one job
    if grp(j) not in {grp(x) for x in same} and len({grp(x) for x in same}) >= HEAVY_PER_KIND:
        return f"heavy: {', '.join(x['name'] for x in same)} run, {HEAVY_PER_KIND} {'GPU' if j.get('gpu') else 'CPU'} jobs above {HEAVY:.0f} GB at a time"
    # 2026-11-23 11:00 (the coordinator): a shared client that joins the clients of its own KEY is tested on real memory only (the
    # formula below, LOW_MEM left at measured peaks), so a third client starts as far as memory allows. Two clients keep the card
    # at 70%, bound by their own CPU, so games follow client cores.
    other = [x for x in same if grp(x) != grp(j)]
    if other:   # a second heavy job of its kind (new since 20:30): declared memory must fit with HEAVY_MARGIN to spare
        d = decl_left(jobs, [j])
        if d < (min(HEAVY_MARGIN, j['lowmem']) if j.get('lowmem') is not None else HEAVY_MARGIN):
            rr = lambda x: room_total([x], decl_room)   # 10:45: the room as decl_left counts it (a client by its expected size, not decl_room)
            big = max((x for x in jobs if x['state'] == 'running' and not x.get('requeue') and not x.get('filler')), key=rr, default=other[0])
            return f"heavy: beside {other[0]['name']}: declared memory would leave {d:.1f} GB of {mem_avail_gb():.1f} available, under {HEAVY_MARGIN:.0f} (largest room: {big['name']}, {rr(big):.1f} GB)"
    # a second heavy job: the running jobs at their measured peaks plus its own need must leave LOW_MEM GB of real memory
    # the coordinator's formula of 17:05: MemAvailable less what running non-filler jobs may still grow to their peaks, less
    # its declared memory (a shared network held already counts once). Fillers count at their present memory, which
    # MemAvailable already holds. (Before 17:05: the shared networks held were also taken off MemAvailable and fillers
    # counted at their peaks; two 7 GB jobs read -2.0 GB for two hours with 16 GB really available.)
    if mem_left(jobs, [j]) < low_for(j, jobs): return f"heavy: beside {hs[0]['name']}: " + mem_text(jobs, [j])   # since 17:10 the one formula of every start
    return None


def mem_critical(jobs):
    """real available memory under MEM_CRIT GB (the coordinator, 2026-11-22 23:05): stop the newest running non-filler
    heavy job by PID (TERM to every process of its cgroup) and requeue it; then none for 60 s, so that its memory comes back
    before a second one goes"""
    if any(now() - x.get('crit_t', 0) < 60 for x in jobs): return
    # 17:50: a --fullroom job (the union) is the last choice: the newest other heavy job goes first
    # 18:15 (the coordinator): never a --fullroom job (the union)
    x = max((x for x in jobs if x['state'] == 'running' and not x.get('filler') and not x.get('fullroom') and x['ram'] > HEAVY and not x.get('requeue') and not x.get('external') and x.get('pid')),
            key=lambda x: x.get('started', 0), default=None)
    if x is None: return
    pids = job_pids(x)
    if not pids: return
    x['requeue'] = True; x['crit_t'] = now()
    for p in pids:
        try: os.kill(p, signal.SIGTERM)
        except OSError: pass
    print(f"{time.strftime('%m-%d %H:%M:%S')} memory critical: {mem_avail_gb():.1f} GB available, under {MEM_CRIT:.0f}: {x['name']} (newest heavy job) is stopped (TERM to pids {pids}) and goes back to the queue", flush=True)
# 17:25 (the coordinator: the union's safety first): a hard memory yield for card clients beside a heavy CPU job. Under
# CARD_STOP_AVAIL GB available every running card filler is STOPPED (a pause keeps its memory) and requeued, and it stays out
# until every heavy CPU job that ran at the stop has ended (memhold). CARD_STOP_AVAIL is above MEM_CRIT (3), because
# mem_critical stops the newest heavy non-filler job, which beside a client is the union itself.
CARD_STOP_AVAIL = 3.5
def reserve_clear(jobs):
    """18:20 (the coordinator): while a reserved head waits, the d4 CPU fillers that run are stopped and requeued (their
    written games stay); the reserve gate keeps every CPU filler out until the head starts"""
    R = reserved_head(jobs)
    if R is None or R['state'] != 'queued': return
    for x in [x for x in jobs if is_d4(x)]: requeue_d4(x, jobs, f"the start window of {R['name']}")
# 18:47 (the coordinator): while a --fullroom job runs and MemAvailable falls under EMERG_AVAIL GB, every other running job
# is stopped and requeued, except jobs marked --emkeep (tech_1123_215103, 0.2 GB), so the kernel OOM killer never picks an
# agent process. Stops are TERM to every process of the job's cgroup, then none for 30 s while their memory comes back.
EMERG_AVAIL = 2.5
def emergency_stop(jobs):
    H = [x for x in jobs if x['state'] == 'running' and x.get('fullroom')]
    if not H or mem_avail_gb() >= EMERG_AVAIL or any(now() - x.get('emerg_t', 0) < 30 for x in jobs): return
    for x in jobs:
        if x['state'] != 'running' or x.get('fullroom') or x.get('emkeep') or x.get('external') or x.get('requeue'): continue
        pids = job_pids(x) if x.get('cgroup') else []
        x['requeue'] = True; x['emerg_t'] = now()
        if x.get('paused'): scope_ctl(x, 'thaw')
        if x.get('unit'): subprocess.run(['systemctl', '--user', 'stop', '--no-block', x['unit'] + '.scope'], capture_output=True, timeout=30)
        for p in pids:
            try: os.kill(p, signal.SIGTERM)
            except OSError: pass
        if card_filler(x) or x.get('filler') or x.get('emguard'): x['memhold'] = [h['id'] for h in H]
        print(f"{time.strftime('%m-%d %H:%M:%S')} EMERGENCY: {mem_avail_gb():.1f} GB available, under {EMERG_AVAIL:g}, beside {H[0]['name']}: {x['name']} is stopped and goes back to the queue", flush=True)
def stepaside(jobs):
    """17:35: a --fullroom job whose --early was set to 0 (its late peak comes): stop every running card filler and hold it
    until that job ends"""
    for H in jobs:   # 18:15: the early phase also ends EARLY_S after the start
        if H['state'] == 'running' and H.get('fullroom') and H.get('early') and now() >= early_end(H): H.pop('early', None); H['stepaside'] = True
    for H in jobs:
        if H['state'] != 'running' or not H.pop('stepaside', None): continue
        H['late'] = True
        for x in jobs:
            if x['state'] != 'running' or not card_filler(x) or x.get('requeue') or not x.get('unit') or x.get('external'): continue
            x['requeue'] = True; x['memhold'] = [H['id']]
            if x.get('paused'): scope_ctl(x, 'thaw')
            subprocess.run(['systemctl', '--user', 'stop', '--no-block', x['unit'] + '.scope'], capture_output=True, timeout=30)
            print(f"{time.strftime('%m-%d %H:%M:%S')} step aside: card filler {x['name']} is stopped before the late peak of {H['name']} and stays out until it ends", flush=True)
        for x in jobs:   # queued card fillers wait for its end too
            if x['state'] == 'queued' and card_filler(x): x['memhold'] = [H['id']]
def card_mem_stop(jobs):
    hv = [x['id'] for x in jobs if x['state'] == 'running' and not x.get('gpu') and not x.get('filler') and x['ram'] > HEAVY and not x.get('requeue')]
    cf = [x for x in jobs if x['state'] == 'running' and card_filler(x) and not x.get('requeue') and x.get('unit') and not x.get('external')]
    for x in cf:
        x['requeue'] = True; x['memhold'] = hv
        if x.get('paused'): scope_ctl(x, 'thaw')
        subprocess.run(['systemctl', '--user', 'stop', '--no-block', x['unit'] + '.scope'], capture_output=True, timeout=30)
        print(f"{time.strftime('%m-%d %H:%M:%S')} memory yield: {mem_avail_gb():.1f} GB available, under {CARD_STOP_AVAIL:g}: card filler {x['name']} is stopped and stays out until {', '.join(y['name'] for y in jobs if y['id'] in hv) or 'none'} end", flush=True)
    return bool(cf)
def low_memory(jobs):
    """guard (2): the available memory is under LOW_MEM: pause the newest running filler (one a plan)"""
    x = max((x for x in jobs if x['state'] == 'running' and x.get('filler') and not x.get('paused') and not x.get('stopped') and x.get('unit') and not x.get('external')), key=lambda x: x.get('started', 0), default=None)
    if x is not None and is_d4(x): requeue_d4(x, jobs, 'memory low'); return   # 23:30: stopping frees its memory, freezing does not
    if x is None or not scope_ctl(x, 'freeze'): return
    x['paused'] = now(); x['pcores'] = x['corelist']; x['corelist'] = []
    print(f"{time.strftime('%m-%d %H:%M:%S')} pause filler {x['name']}: memory low ({mem_avail_gb():.1f} GB available, under {LOW_MEM:.0f})", flush=True)


D8_MARKS = ('macroxue/play.sh', 'sched/d8two.sh')
D8_CMD = os.environ.get('G2048_Q_D8CMD')   # a stand-in command for the requeued d8 job, for tests of the planner
def is_d8(x): c = ' '.join(x.get('cmd', [])); return any(m in c for m in D8_MARKS)
def play_depth(x):
    """the search depth of a macroxue play.sh or d8two.sh job (its first argument), 0 when unknown"""
    c = x.get('cmd', [])
    for i, a in enumerate(c[:-1]):
        if a.endswith('play.sh') or a.endswith('sched/d8two.sh'):
            try: return int(c[i + 1])
            except ValueError: return 0
    return 0
D4_GAMES = 1000   # per series; a requeued filler runs two series on its core, so 2,000 d4 games a job (the coordinator, 19:15)
def next_d8_seeds():
    """two fresh seeds for a requeued d8two.sh job: 61001 upward, 1000 apart (runs/q/d8seed holds the next one)"""
    try: a = int(open(Q + '/d8seed').read())
    except (OSError, ValueError): a = 61001
    with open(Q + '/d8seed.tmp', 'w') as f: f.write(str(a + 2000))
    os.replace(Q + '/d8seed.tmp', Q + '/d8seed'); return a, a + 1000


def is_d4(x):
    """a running d4 (or other shallow) macroxue filler: each game is written as it ends and takes seconds, so stopping it
    loses almost nothing, while freezing it keeps its memory (23:30)"""
    return x['state'] == 'running' and x.get('filler') and is_d8(x) and 0 < play_depth(x) < 8 and x.get('unit') and not x.get('external') and not x.get('stopped') and not x.get('requeue')


def requeue_d4(x, jobs, why, tag='d4 stop'):
    """stop the macroxue filler x (its written games stay) and queue a fresh runs/sched/d8two.sh d4 filler with new seeds"""
    a, b = next_d8_seeds(); name = f"net_d4_{a}"
    os.makedirs(ROOT + '/runs/sched/d8', exist_ok=True)
    x['note'] = f"stopped for {why}: the game in progress is lost, the written games stay; requeued as {name}"
    if x.get('paused'): scope_ctl(x, 'thaw')
    try: subprocess.run(['systemctl', '--user', 'stop', x['unit'] + '.scope'], capture_output=True, timeout=60)
    except Exception: pass
    x['stopped'] = True; x['corelist'] = []   # its core is free now; the daemon records the end at its next loop
    x.pop('paused', None); x.pop('pcores', None)
    if play_depth(x) >= 8:   # 2026-11-23: a stopped d8 filler comes back as d8 (ensure_d8 queues it), not as d4
        print(f"{time.strftime('%m-%d %H:%M:%S')} {tag}: {x['name']} ({x.get('mem', 0):.1f} GB) stopped for {why}; a fresh d8 filler takes its place", flush=True)
        x['note'] = f"stopped for {why}: the game in progress is lost, the written games stay; a fresh d8 filler is queued"; return
    n = new_job(jobs, name, dict(cores='1', ram='4', filler=True, kind='net'))
    n.update(cmd=(shlex.split(D8_CMD) if D8_CMD else ['runs/sched/d8two.sh', '4', str(a), str(b), str(D4_GAMES), f'q{a}', f'q{b}', '1.5']),
             out=f"{ROOT}/runs/sched/d8/{name}.log", err=f"{ROOT}/runs/sched/d8/{name}.log", mark=False, d8rule=True)
    jobs.append(n)
    print(f"{time.strftime('%m-%d %H:%M:%S')} {tag}: {x['name']} ({x.get('mem', 0):.1f} GB) stopped for {why}; requeued as the filler {name} (seeds {a}, {b})", flush=True)


D8_KEEP = Q + '/d8_keep'   # the file exists: one d8 filler is always alive (the coordinator, 2026-11-23 07:10); remove it to stop
D8_GAMES = 60              # per series, as the d8 fillers of 2026-11-21 (about 8 hours a series)
def ensure_d8(jobs):
    """the daemon, every plan: while D8_KEEP exists, keep one d8 filler queued or running for the networks agent (block
    network from the first move, blk0b, wants more d8 games). Traces macroxue/run/mx_d8_nSEED.bin, as the d8 games before."""
    if not os.path.exists(D8_KEEP): return
    if any(x['state'] in ('queued', 'running') and x.get('filler') and play_depth(x) >= 8 and not x.get('stopped') and not x.get('requeue') for x in jobs): return
    a, b = next_d8_seeds(); name = f"net_d8_{a}"
    os.makedirs(ROOT + '/runs/sched/d8', exist_ok=True)
    n = new_job(jobs, name, dict(cores='1', ram='4', filler=True, kind='net', value='51'))   # 51: ahead of the d4 fillers on a spare core
    n.update(cmd=(shlex.split(D8_CMD) if D8_CMD else ['runs/sched/d8two.sh', '8', str(a), str(b), str(D8_GAMES), f'n{a}', f'n{b}', '1.5']),
             out=f"{ROOT}/runs/sched/d8/{name}.log", err=f"{ROOT}/runs/sched/d8/{name}.log", mark=False, d8rule=True)
    jobs.append(n)
    print(f"{time.strftime('%m-%d %H:%M:%S')} d8 keep: queued the filler {name} (seeds {a}, {b}, {D8_GAMES} games a series, traces macroxue/run/mx_d8_n{a}.bin and n{b})", flush=True)


def d8_make_room(j, jobs, d4_only=False):
    """the coordinator's rule of 2026-11-21 17:20: a heavy GPU job that the memory check blocks stops d8 fillers, oldest
    first, until it fits. A d8 job writes each game when it ends, so a stop loses only the game in progress (about 8
    minutes). Each stopped one goes back to the queue as a fresh runs/sched/d8two.sh filler with new seeds. True when it
    stopped some."""
    # 19:15 (the coordinator): stopped jobs come back as d4 fillers, and one d8 filler always stays alive. The d4 jobs
    # this rule made go first (a d4 game takes seconds, so a stop loses almost nothing), then d8 jobs, oldest first.
    # 21:42 (the coordinator): the d4 fillers of other agents may be stopped too (each game is written as it ends).
    if not yield_helps(j, jobs): return False   # 2026-11-25 20:20
    live = [x for x in jobs if x['state'] == 'running' and x.get('filler') and is_d8(x) and x.get('unit') and not x.get('requeue') and not x.get('stopped') and not x.get('external')]
    d8s = sorted((x for x in live if play_depth(x) >= 8), key=lambda x: x.get('started', 0))
    mine4 = sorted((x for x in live if 0 < play_depth(x) < 8), key=lambda x: x.get('started', 0))
    vict = mine4 + ([] if d4_only else d8s[:-1])   # 2026-11-23 02:15: a CPU job stops d4 fillers only
    short = LOW_MEM - mem_left(jobs, [j]); take, freed = [], 0.0
    if any(x['state'] == 'running' and x['ram'] > HEAVY and x is not j and bool(x.get('gpu')) == bool(j.get('gpu')) for x in jobs): short = max(short, HEAVY_MARGIN - decl_left(jobs, [j]))   # 20:30: the declared fit beside a heavy job
    for x in vict:
        if freed >= short: break
        take.append(x); freed += x.get('rmem', x.get('mem', 0.0))   # 09:00: a stop frees its real memory; its read cache was free already
    if not take or freed < short: return False   # stopping every d8 filler would not make it fit: stop none
    os.makedirs(ROOT + '/runs/sched/d8', exist_ok=True)
    for x in take: requeue_d4(x, jobs, f"the {'GPU' if j.get('gpu') else 'CPU'} job {j['name']}", 'd8 stop' if j.get('gpu') else 'd4 stop')
    j['d8_t'] = now()   # fillers wait while this job takes the room (17:45: fresh fillers had started on it first)
    return True


def card_can_start(jobs):
    """a queued card job whose deps are done has room on the card and memory now (the card goes first, 2026-11-23 02:15)"""
    names = {x['name']: x for x in jobs}
    return next((g for g in jobs if g['state'] == 'queued' and cardmib(g) >= CARD_MIN_GPU and all(names.get(d, {}).get('state') == 'done' for d in g['after'])
                 and not heavy_block(g, jobs) and gpu_plan_free(jobs) >= gpu_need(g, jobs) + GPU_MARGIN and mem_left(jobs, [g]) >= LOW_MEM), None)
def cpu_make_room(j, jobs):
    """a non-filler CPU job that waits for memory stops d4 fillers when that makes it fit, but never while a card job could
    start now (the coordinator, 2026-11-23 02:15). True when it stopped some."""
    if j.get('gpu') or j.get('filler') or card_can_start(jobs): return False
    return d8_make_room(j, jobs, d4_only=True)


def eff_value(x): return -1e9 if x.get('filler') else x['value']


CYCLE_AFTER = float(os.environ.get('G2048_Q_CYCLE', 300))      # a wait cycle with no start for this long is an alarm (2026-11-22 20:25)
CARD_IDLE_AFTER = float(os.environ.get('G2048_Q_CARDIDLE', 600))  # the card without a job this long while a card job is queued (the coordinator, 20:25)
def wait_cycle(jobs):
    """names of queued jobs whose waits point at each other in a loop (each wait names the next job), or []. Seen
    19:38 to 20:13 on 2026-11-22: GPU first and the value reservation pointed at each other and nothing started."""
    import re
    q = {x['name']: x for x in jobs if x['state'] == 'queued'}
    pat = {n: re.compile(r'(?<!\w)' + re.escape(n) + r'(?!\w)') for n in q}
    nxt = {n: [m for m in q if m != n and pat[m].search(q[n].get('wait') or '')] for n in q}
    for s0 in q:   # follow the waits from each job; a job seen twice on one path closes a loop
        path, n = [], s0
        while n is not None and n not in path:
            path.append(n); n = nxt[n][0] if nxt[n] else None
        if n is not None: return path[path.index(n):]
    return []
def card_idle(jobs):
    """(seconds, the first queued card job) when no card job runs and one is queued, else None; idle is counted from
    the last end of a card job or the time the queued job was added, whichever is later"""
    card = [x for x in jobs if cardmib(x) >= CARD_MIN_GPU]
    if any(x['state'] == 'running' for x in card): return None
    q = [x for x in card if x['state'] == 'queued']
    if not q: return None
    last = max([x.get('ended', 0) for x in card if x['state'] not in ('queued', 'running')] + [0])
    g = min(q, key=lambda x: x['added'])
    return now() - max(last, g['added']), min(q, key=lambda x: (-x['value'], x['added']))
def alarm_text(jobs):
    f = [x for x in jobs if x.get('fail_alarm') and not x.get('acked')]
    parts = []
    c = wait_cycle(jobs)
    last_start = max([x.get('started', 0) for x in jobs] + [0])
    if c and now() - last_start > CYCLE_AFTER:
        parts.append(f"WAIT CYCLE {' -> '.join(c)} -> {c[0]}, nothing started for {(now() - last_start) / 60:.0f} min")
    ci = card_idle(jobs)
    if ci and ci[0] > CARD_IDLE_AFTER:
        parts.append(f"CARD IDLE {ci[0] / 60:.0f} min with {sum(1 for x in jobs if x['state'] == 'queued' and cardmib(x) >= CARD_MIN_GPU)} card jobs queued; {ci[1]['name']} waits: {(ci[1].get('wait') or '?')[:90]}")
    if f:
        parts.append('FAILED ' + ', '.join(f"{x['name']} ({x['fail_alarm']} at {time.strftime('%H:%M', time.localtime(x.get('ended', 0)))})" for x in f[-4:])
                     + (f" and {len(f) - 4} more" if len(f) > 4 else '') + ' (q.py ack NAME)')
    return ('ALARM ' + '; '.join(parts) + ' | ') if parts else ''


def cpu_stat():
    f = [int(v) for v in open('/proc/stat').readline().split()[1:9]]
    return sum(f), f[3] + f[4]   # total, idle + iowait
def util_sample(jobs, prev):
    """one line of runs/q/util.jsonl (the daemon, every UTIL_EVERY seconds)"""
    tot, idle = cpu_stat(); ncpu = os.cpu_count() or 16
    busy = None if not prev else round(ncpu * (1 - (idle - prev['idle']) / max(tot - prev['tot'], 1)), 2)
    prev.update(tot=tot, idle=idle)
    roles = {}
    for x in jobs:
        if x['state'] != 'running': continue
        r = roles.setdefault(x.get('kind') or '?', dict(cores=0, fcores=0, thr=0.0, fthr=0.0, mem=0.0, gpu=0, paused=0))
        f = bool(x.get('filler')); n = 0 if x.get('short') or x.get('low') else len(x['corelist'])
        r['fcores' if f else 'cores'] += n
        r['fthr' if f else 'thr'] += round(x.get('util', 0) * len(x['cpus']) * (0 if x.get('paused') else 1), 2)
        r['mem'] += round(x.get('mem', 0), 2); r['gpu'] += gpu_held(x); r['paused'] += 1 if x.get('paused') else 0
    # power tells compute from the desktop: gnome-shell alone reads 27 to 43% use at 7 W in P8 (2026-11-21 13:31)
    try: g = [float(v) for v in subprocess.run(['nvidia-smi', '--query-gpu=utilization.gpu,memory.used,power.draw', '--format=csv,noheader,nounits'], capture_output=True, text=True, timeout=20).stdout.split(',')]
    except Exception: g = [None, None, None]
    q = {}
    for x in jobs:
        if x['state'] == 'queued': q.setdefault(x.get('kind') or '?', []).append((x.get('wait') or '')[:40])
    rec = dict(t=round(now()), busy=busy, ncpu=ncpu, free_cores=len(free_cores(jobs)), roles=roles, gpu_util=g[0], gpu_mem=g[1] if len(g) > 1 else None, gpu_w=g[2] if len(g) > 2 else None,
               avail=round(mem_avail_gb(), 1), budget=round(budget_used(jobs), 1), disk_sys=round(sys_free_gb()), disk_data=round(disk_free_gb()),
               queued=q, alarms=[],
               frozen=round(sum(x.get('mem', 0) for x in jobs if x['state'] == 'running' and x.get('paused')), 1))   # GB held by paused fillers (23:35)
    try:
        with open(Q + '/util.jsonl', 'a') as f: f.write(json.dumps(rec) + '\n')
    except OSError: pass


def util_hours(hours):
    """the hour table of the idle audit (23:35): idle threads, free cores, card held and in compute, available and frozen
    memory, and what queued jobs waited on"""
    import collections
    t0 = now() - hours * 3600
    try: rows = [r for r in (json.loads(l) for l in open(Q + '/util.jsonl')) if r['t'] >= t0 and r.get('busy') is not None and 'roles' in r]
    except OSError: rows = []
    H = collections.defaultdict(list)
    for r in rows: H[time.strftime('%m-%d %H', time.localtime(r['t']))].append(r)
    print("hour      min  idle thr  free cores  card held  card>20W  avail GB  frozen GB  queued jobs by wait (per minute)")
    for h, us in sorted(H.items()):
        n = len(us); w = collections.Counter(v.split(':')[0] for u in us for vs in u.get('queued', {}).values() for v in vs)
        held = sum(1 for u in us if any(x.get('gpu', 0) > 1000 for x in u['roles'].values())) / n
        print(f"{h}  {n:4d}  {sum(u['ncpu'] - u['busy'] for u in us) / n:8.1f}  {sum(u['free_cores'] for u in us) / n:10.2f}  {held * 100:8.0f}%  {sum(1 for u in us if (u.get('gpu_w') or 0) > 20) / n * 100:7.0f}%"
              f"  {sum(u.get('avail', 0) for u in us) / n:8.1f}  {sum(u.get('frozen', 0) for u in us) / n:9.1f}  " + ' '.join(f"{k}={v / n:.1f}" for k, v in w.most_common(5)))


def util_report(hours):
    """idle fractions from runs/q/util.jsonl"""
    t0 = now() - hours * 3600
    try: rows = [r for r in (json.loads(l) for l in open(Q + '/util.jsonl')) if r['t'] >= t0]
    except (OSError, ValueError): rows = []
    if not rows: print('no utilisation log for that time yet (runs/q/util.jsonl): see `q.py history`'); return
    n = len(rows); b = [r['busy'] for r in rows if r.get('busy') is not None]; nc = rows[-1].get('ncpu', 16)
    gu = [r['gpu_util'] for r in rows if r.get('gpu_util') is not None]
    gj = sum(1 for r in rows if any(v['gpu'] > 0 for v in r['roles'].values()))
    print(f"{n} samples from {time.strftime('%m-%d %H:%M', time.localtime(rows[0]['t']))} to {time.strftime('%m-%d %H:%M', time.localtime(rows[-1]['t']))}")
    if b: print(f"CPU: {sum(b) / len(b):.1f} of {nc} threads busy on average ({100 * (1 - sum(b) / len(b) / nc):.0f}% idle); minutes under half busy: {100 * sum(1 for v in b if v < nc / 2) / len(b):.0f}%")
    print(f"cores: {sum(r['free_cores'] for r in rows) / n:.2f} of {NCORES} with no job on average")
    gw = [r['gpu_w'] for r in rows if r.get('gpu_w') is not None]
    if gu: print(f"GPU: {sum(gu) / len(gu):.0f}% use on average (the desktop alone reads about 30% at 7 W); a planner job held the card in {100 * gj / n:.0f}% of the minutes" + (f"; drew over 20 W (compute) in {100 * sum(1 for v in gw if v > 20) / len(gw):.0f}%, {sum(gw) / len(gw):.0f} W on average" if gw else ''))
    rs = sorted({k for r in rows for k in r['roles']})
    for k in rs:
        c = [r['roles'].get(k, {}) for r in rows]
        print(f"  {k:<8} cores {sum(v.get('cores', 0) for v in c) / n:.2f} (fillers {sum(v.get('fcores', 0) for v in c) / n:.2f}), busy threads {sum(v.get('thr', 0) for v in c) / n:.2f} (fillers {sum(v.get('fthr', 0) for v in c) / n:.2f}), memory {sum(v.get('mem', 0) for v in c) / n:.1f} GB, GPU {sum(v.get('gpu', 0) for v in c) / n:.0f} MiB")
    al = {}
    for r in rows:
        for k, _ in r.get('alarms', []): al[k] = al.get(k, 0) + 1
    dt = (rows[-1]['t'] - rows[0]['t']) / max(n - 1, 1)   # seconds between samples
    if al: print('alarm minutes: ' + ', '.join(f"{k} {v * dt / 60:.0f}" for k, v in al.items()))


def history_report(hours):
    """idle fractions rebuilt from the jobs of runs/q/jobs.json (declared cores, CPU time spread over the run, declared GPU)"""
    jobs = load(); t1 = now(); t0 = t1 - hours * 3600; m = int((t1 - t0) // 60) + 1
    held = [0.0] * m; thr = [0.0] * m; gpu = [0] * m; roles = {}
    for x in jobs:
        s = x.get('started'); e = x.get('ended') or (t1 if x['state'] == 'running' else None)
        if not s or not e or e < t0 or e <= s: continue
        rate = x.get('cpu', 0) / (e - s); n = 0 if (x.get('short') or x.get('low') or x.get('quiet')) else x['cores']
        k = x.get('kind') or '?'; roles.setdefault(k, [0.0, 0.0])
        for i in range(max(0, int((s - t0) // 60)), min(m, int((e - t0) // 60) + 1)):
            a = max(s, t0 + 60 * i); b = min(e, t0 + 60 * i + 60); f = max(0.0, b - a) / 60
            held[i] += n * f; thr[i] += rate * f; roles[k][0] += n * f / 60; roles[k][1] += rate * f / 60
            if x.get('gpu', 0) >= 1000 and f > 0.5: gpu[i] = 1
    idle = [max(0.0, NCORES - h) for h in held]
    print(f"rebuilt from {len(jobs)} jobs, {hours:.0f} h to {time.strftime('%m-%d %H:%M')} (cores as declared; claims and pauses are not seen)")
    print(f"cores with no job: {sum(idle) / m:.2f} of {NCORES} on average ({100 * sum(idle) / m / NCORES:.0f}% idle); minutes with 2 or more idle cores: {100 * sum(1 for v in idle if v >= 2) / m:.0f}%")
    print(f"CPU threads busy (CPU time of the jobs): {sum(thr) / m:.1f} of 16 ({100 * (1 - sum(thr) / m / 16):.0f}% idle)")
    print(f"GPU: no planner job held the card in {100 * (1 - sum(gpu) / m):.0f}% of the minutes")
    gaps, run = [], 0
    for i, v in enumerate(gpu + [1]):
        if v == 0: run += 1
        else:
            if run >= 20: gaps.append((i - run, run))
            run = 0
    for i, n in sorted(gaps, key=lambda g: -g[1])[:6]: print(f"  GPU without a job: {time.strftime('%H:%M', time.localtime(t0 + 60 * i))} for {n} min")
    for k, (c, t) in sorted(roles.items(), key=lambda r: -r[1][0]): print(f"  {k:<14} {c:6.1f} core-hours held, {t:6.1f} thread-hours of CPU")


# 2026-11-24 13:45 (the coordinator: Lean's union solve math_1124_133357, 7 cores, 19 GB, value 56, needs a real start
# window): a reserved job (q.py set NAME --reserve 1) holds a reservation once it is the heavy head (no ready heavy job of
# higher value waits). From then on another job starts only when its estimate ends before the reserved job's shadow time
# (cores: shadow_time; memory: mem_shadow; unknown: now + BACKFILL_CAP). Card clients and fillers are not held: fillers give
# their cores and memory back on the usual rules, and card clients are planned to live beside it.
def reserved_head(jobs):
    names = {x['name']: x for x in jobs}
    for R in sorted((x for x in jobs if x['state'] == 'queued' and x.get('reserve')), key=lambda x: -eff_value(x)):
        if not all(names.get(d, {}).get('state') == 'done' for d in R['after']): continue
        if any(H is not R and H['state'] == 'queued' and not H.get('filler') and H['ram'] > HEAVY and not H.get('gpu') and eff_value(H) > eff_value(R)
               and all(names.get(d, {}).get('state') == 'done' for d in H['after']) for H in jobs): continue
        return R
    return None
def res_shadow(R, jobs):
    tc = shadow_time(R, jobs); tm = mem_shadow(R, jobs)
    if tc is None or tm is None: return None
    return max(tc, tm)
def reserve_gate(j, jobs):
    # 17:35: card clients that are not fillers are gated too (speed_1124_172548, value 57, a 9 GB card job, started 17:25 in the
    # union's window); fillers stay exempt because they yield when the head can pass
    # 18:20 (the coordinator): CPU fillers wait while a reserved head waits (18:14 four d4 fillers took the cores and 6 to
    # 8 GB the union waited for, the moment its floor dropped); card fillers yield and stay exempt
    if j.get('filler') and not card_filler(j):
        R = reserved_head(jobs)
        if R is not None: return f"reserve: CPU fillers wait until {R['name']} starts"
    if j.get('filler') or j.get('reserve') or j.get('short') or j.get('low') or j.get('quiet'): return None
    R = reserved_head(jobs)
    if R is None: return None
    t = res_shadow(R, jobs); e = est_wall(j)
    # 17:35: without a shadow time the backfill limit is BACKFILL_CAP after the head first waited here, not a rolling now() +
    # BACKFILL_CAP (tech_1124_172948, 3600 s, started 17:29 and moved the union's window from 17:25 to 18:30)
    if t is None and 'res_t0' not in R: R['res_t0'] = now()
    lim = t if t is not None else R['res_t0'] + BACKFILL_CAP
    if e is not None and now() + e <= lim: return None
    return f"reserve: {R['name']} has the start window, from about {time.strftime('%H:%M', time.localtime(lim))}" + ('' if t is not None else ' (or later: running jobs without an estimate)')
def why_not(j, jobs):
    """None if job j can start now, else the reason it waits"""
    names = {x['name']: x for x in jobs}
    for d in j['after']:
        st = names.get(d, {}).get('state')
        if st != 'done': return f'after {d} ({st})'
    if j.get('memhold'):   # 17:25: stopped by the hard memory yield; back when the heavy jobs of that moment have ended
        hr = [x['name'] for x in jobs if x['id'] in j['memhold'] and x['state'] == 'running']
        if hr: return f"memory yield (or step aside), back when {', '.join(hr)} end"
        j.pop('memhold', None)
    L = next((x for x in jobs if x['state'] == 'running' and x.get('fullroom') and x.get('late')), None)
    # 2026-11-24 22:05 (the coordinator: tech A's lossfind beside the union): an --emguard job is counted at its own memory and
    # the emergency stop (EMERG_AVAIL) protects the --fullroom job: it stops and requeues it, and memhold keeps it out until the end
    if L is not None and j['ram'] > LATE_MAX and not j.get('emguard'): return f"late phase: {L['name']} nears its peak; no job above {LATE_MAX:g} GB starts until it ends"
    q = quiet_running(jobs)
    if q: return f"benchmark window of {q['name']} (at most {QUIET_LIMIT:.0f} s)"
    if mem_avail_gb() < LOW_MEM: return f"memory low: {mem_avail_gb():.1f} GB available, under {LOW_MEM:.0f}: no job starts (fillers are paused first)"
    h = reserve_gate(j, jobs)
    if h: return h
    h = heavy_block(j, jobs)
    if h: return h
    h = card_share_gate(j, jobs)
    if h: return h
    h = card_hold(j, jobs)
    if h: return h
    if sys_free_gb() < SYS_RESERVE: return f"system disk: {SYS_DISK} has {sys_free_gb():.0f} GB free, no job starts under {SYS_RESERVE:.0f} (largest scratch directories: {scratch_text()}): delete closed runs' files"
    if j.get('low'):
        # 2026-11-24 19:20 (the coordinator: scale 2, math_1124_183036, gets the first room): a low job waits while a low job of
        # higher value is ready and waits for memory or threads, so a smaller one does not take the room first
        for H in jobs:
            # 19:50 (the coordinator): a card client never queues behind a CPU low job (it uses a thread at about 20%; seen 19:46:
            # architecture's smoke test speed_1124_194548 waited on "low order: math_1124_193553" with the card at 0%)
            if card_client(j): break
            if H is j or H['state'] != 'queued' or not H.get('low') or eff_value(H) <= eff_value(j) or not all(names.get(d, {}).get('state') == 'done' for d in H['after']): continue
            if (H.get('wait') or '').startswith(('memory', 'idle second threads', 'low order')): return f"low order: {H['name']} (value {H['value']:.0f}) waits and goes first"
        # 19:45: a low job declared at SHORT_SMALL GB or less starts with SHORT_LOW left, as in the fast lane (its scope caps it)
        # 20:25: a low card client has the floor of a card client (low_for: CLIENT_LOW with a known profile)
        mj = [x for x in jobs if not (x['state'] == 'running' and x.get('fullroom'))] if j.get('emguard') else jobs
        if mem_left(mj, [j]) < (j['lowmem'] if j.get('lowmem') is not None else low_for(j, jobs) if card_client(j) else SHORT_LOW if j['ram'] <= SHORT_SMALL else LOW_MEM): return 'memory: ' + mem_text(mj, [j]) + (' (--emguard: the --fullroom job not counted)' if j.get('emguard') else '')
        if j['gpu'] and gpu_plan_free(jobs) < gpu_need(j, jobs) + GPU_MARGIN: return gpu_why(j, jobs)
        if j.get('oncpu'):   # 22:05: the threads named by --oncpu (shared with their owner at nice 19), never a closed core
            bad = [c for c in j['oncpu'] if c in late_seconds(jobs)]
            return f"--oncpu: threads {bad} are on the cores of a --fullroom or --noguests job" if bad else None
        if len(low_cpus(j, jobs)) < j['cores']: return f"idle second threads: needs {j['cores']}, {len(low_cpus(j, jobs))} idle (the cores of memory-bound jobs and of card jobs under {SOAK_UTIL:.0%} of their threads)"
        # 2026-11-24 19:00: GPU first on the idle second threads too. Seen 18:57: math_1124_184029 (--low, value 56) took
        # threads 7 and 13 a few seconds before the card filler speed_1124_183549 could, and the card sat at 0% (idle 23 min).
        # A low CPU job leaves one idle thread to a card filler that is queued for a core with room on the card.
        if not j['gpu']:
            names = {x['name']: x for x in jobs}
            g = next((x for x in jobs if x['state'] == 'queued' and card_client(x) and all(names.get(d, {}).get('state') == 'done' for d in x['after'])
                      and ((x.get('wait') or '').startswith('cores') or x.get('wait') == 'filler: a job waits for its lent cores back' or ((x.get('wait') or '').startswith('filler: ') and (x.get('wait') or '').endswith(' waits for cores'))) and gpu_plan_free(jobs) >= gpu_need(x, jobs) + GPU_MARGIN
                      and heavy_block(x, jobs) is None and not reserve_gate(x, jobs) and mem_left(jobs, [j, x]) >= low_for(x, jobs)), None)
            if g is not None and len(idle_seconds(jobs)) - j['cores'] < 1: return f"GPU first: {g['name']} is queued for an idle second thread with room on the card"
        return None
    if j.get('quiet') or j.get('short'):
        if j.get('quiet') and now() - quiet_last() < QUIET_EVERY: return f"benchmark windows are {QUIET_EVERY / 60:.0f} minutes apart: the next one opens at {time.strftime('%H:%M:%S', time.localtime(quiet_last() + QUIET_EVERY))}"
        if j.get('short') and sum(1 for x in jobs if x['state'] == 'running' and x.get('short')) >= SHORT_MAX: return f'fast lane: {SHORT_MAX} short jobs run already'
        # 2026-11-24 19:40 (architecture: speed_1124_191938, a 45 s check, and speed_1124_193447 waited from 19:19 on "it would leave
        # 2.7, under 4" beside the union): a fast-lane job declared at SHORT_SMALL GB or less is capped there by its scope, so it
        # starts with SHORT_LOW GB left (a per-job --lowmem wins); larger short jobs and benchmark windows keep LOW_MEM
        fl = j['lowmem'] if j.get('lowmem') is not None else SHORT_LOW if (j.get('short') and j['ram'] <= SHORT_SMALL) else LOW_MEM
        # 2026-11-27 18:15 (cand74): a fast-lane job of SHORT_REAL_MAX GB or less lives SHORT_LIMIT s at most, so the growth room
        # of the running jobs is not its concern: it starts when the memory really available less its declaration leaves
        # SHORT_REAL GB. Seen 18:12: five fast-lane reads of four agents waited on 8.1 GB of counted room with 8.9 GB available
        if mem_left(jobs, [j]) < fl and not (j.get('short') and not j['gpu'] and j['ram'] <= SHORT_REAL_MAX and mem_avail_gb() - j['ram'] >= SHORT_REAL): return 'memory: ' + mem_text(jobs, [j])
        if j['gpu'] and gpu_plan_free(jobs) < gpu_need(j, jobs) + GPU_MARGIN: return gpu_why(j, jobs)
        return None
    if j.get('filler') and j.get('yhold'):
        # 13:10: a filler stopped for a waiting job stays out while that job still waits (up to YHOLD s). 13:00 to 13:03 the
        # basegen card filler started and was stopped every 6 s, 30 times, for two jobs that could not start anyway.
        w = next((x for x in jobs if x['id'] == j['yhold'][0]), None)
        # 14:05: only while the waiter still waits on what the filler gave (GPU, memory, the heavy guard); 14:01:40 a card filler
        # gave the card to a value-50 card job that then waited on a value reserve, and the filler stayed out with the card idle
        if w is not None and w['state'] == 'queued' and now() - j['yhold'][1] < YHOLD: return f"filler: it yielded to {w['name']}, which still waits"
        # 2026-11-24 20:10: and while that job runs with a young peak (the formula counts a young job at YOUNG_MIN or YOUNG_FRAC of
        # its memory, not at what it will reach), up to YHOLD_RUN s. Seen 20:06:54: the basegen client yielded to Lean's
        # math_1124_193553 (5 GB, real peak about 4), and 2 s later it started again beside it at 0.7 GB
        if w is not None and w['state'] == 'running' and now() - j['yhold'][1] < YHOLD_RUN and not (w.get('rpeak_t') and now() - w['rpeak_t'] > PEAK_STABLE):
            return f"filler: it yielded to {w['name']}, which runs and still grows (back when its peak holds {PEAK_STABLE / 60:.0f} min)"
        j.pop('yhold', None)
    if j.get('filler'):
        # 2026-11-23 23:20, preemptive backfill (EASY backfilling, Lifka 1995, with preemption in place of runtime estimates): a
        # filler may take free cores that a waiting job cannot use yet (it needs more than are free). When the job's cores
        # come free, pause_fillers pauses the filler at once. Before, 3 cores sat idle up to 18 min at a time (01:54, 21:05).
        nf = len(free_cores(jobs))
        w = next((x for x in jobs if x['state'] == 'queued' and not x.get('filler') and (x.get('wait') or '').startswith('cores') and (x['cores'] <= nf or j.get('nopause'))), None)
        if w: return f"filler: {w['name']} waits for cores"
        w = next((x for x in jobs if x['state'] == 'queued' and now() - x.get('d8_t', 0) < 120), None)
        if w: return f"filler: {w['name']} takes the room the d8 stops made"
        # 10:23: a card filler waits only for paused card fillers (a paused CPU filler kept both basegen card fillers out, card at two clients)
        if any(x.get('paused') and (card_filler(x) or not card_filler(j)) for x in jobs if x['state'] == 'running'): return 'filler: paused fillers go on first'
        if any(shrunk(x) for x in jobs): return 'filler: a job waits for its lent cores back'   # 23:26: fresh d4 fillers started on owed cores and were stopped again at once
    if mem_left(jobs, [j]) < low_for(j, jobs): return 'memory: ' + mem_text(jobs, [j])   # 17:10: the one formula; the declared sum is shown only
    # value reserves the budget: a queued job of higher value that waits for memory keeps what it lacks (top of the file)
    names = {x['name']: x for x in jobs}
    for J in jobs:
        if J is j or J['state'] != 'queued' or J.get('filler') or eff_value(J) <= eff_value(j) or J['ram'] > 26 or J.get('short') or J.get('quiet'): continue
        if not (J.get('wait') or '').startswith(('memory', 'GPU first', 'yields')) or not all(names.get(d, {}).get('state') == 'done' for d in J['after']): continue
        if (J.get('wait') or '').startswith(f"GPU first: {j['name']} "): continue   # 20:15: J defers to j itself, so j may not wait for J (no cycle)
        if cardmib(J) >= CARD_MIN_GPU and gpu_need(J, jobs) + GPU_MARGIN > card_free_for(J, jobs): continue   # 2026-11-23 10:35: J can never fit the card, so it keeps nothing
        # 2026-11-23 02:15 (the coordinator): the card is the scarcer resource. A CPU-only job that cannot start on the memory
        # as it is keeps nothing from a card job. Seen 01:53 to 02:12: net_1123_013829 (15 GB, CPU) held the reservation and
        # 12 card jobs waited, the card idle 20 min. The CPU job gets its room from d4 fillers once the card is taken (cpu_make_room).
        if cardmib(j) >= CARD_MIN_GPU and cardmib(J) < CARD_MIN_GPU and mem_left(jobs, [J]) < LOW_MEM: continue
        # 18:40: J keeps nothing while a --fullroom job runs and J, ending after its early phase, cannot fit until that job
        # ends (data_1124_182824, 9000 s, reserved 3 GB for 3.5 h and held math_1124_183032, 2400 s, which fits the early room)
        H = next((x for x in jobs if x['state'] == 'running' and x.get('fullroom')), None)
        if H is not None and mem_left(jobs, [J]) < low_for(J, jobs) and not (H.get('early') and est_wall(J) is not None and now() + est_wall(J) <= early_end(H) - 300): continue
        if mem_left(jobs, [j, J]) < LOW_MEM: return f"reserved: {J['name']} (value {J['value']:.0f}) waits for memory, and with this job it would have {mem_left(jobs, [j, J]):.1f} GB left"
    if not j['gpu']:
        names = {x['name']: x for x in jobs}
        # a GPU job that the heavy rule holds back keeps nothing (2026-11-21 13:51, the architecture agent: its slot held six small jobs)
        for g in (x for x in jobs if x['state'] == 'queued' and x.get('gpu', 0) and x is not j and all(names.get(d, {}).get('state') == 'done' for d in x['after']) and not heavy_block(x, jobs)):
            # 2026-11-22 20:15: a GPU job that waits for j's own reservation keeps nothing from j. Seen 19:38 to 20:13: tech_1122_191600
            # (value 60) deferred to the GPU filler net_1121_184518, and every GPU job waited for tech's reservation; card and 5 cores idle 35 min
            if (g.get('wait') or '').startswith(f"reserved: {j['name']} "): continue
            # 2026-11-24 20:15: a card job held by a memory yield or by its own yield hold cannot start, so it keeps nothing (20:14:
            # net_1124_184640 waited "GPU first" on the basegen client, which was held until math_1124_193553's peak settles)
            if g.get('memhold') or (g.get('wait') or '').startswith(('filler: it yielded to', 'memory yield')): continue
            # 2026-11-26 21:00 (the coordinator, 20:58): a filler or a job that yields keeps nothing either. Seen 20:53 to 20:57:
            # data_1126_205349 (value 70, CPU) waited "GPU first" on the filler speed_1126_204956_267020 (value 20), which had yielded
            # to speed_1126_204956_266994 (value 64, its wait "card cap", so the yield-hold text above missed it), and 266994 waited
            # "reserved" behind the data job: a cycle, nothing started until the filler was cancelled by hand
            # A card job that card_hold holds for a higher card job keeps nothing too (the higher one is counted itself when it has room)
            if g.get('filler') or g.get('yields') or g.get('yhold') or (g.get('wait') or '').startswith('card held:'): continue
            # 2026-11-27 (cand71, the coordinator 17:00): the rule respects values. A queued card client of lower value never
            # holds back a higher-value job; at equal value the card job still goes first. Seen in the evening model: arm 1 of
            # Lean's pair (value 59) waited 52 minutes "GPU first" on a value 55 client that itself waited for cores
            if eff_value(g) < eff_value(j): continue
            if gpu_plan_free(jobs) >= gpu_need(g, jobs) + GPU_MARGIN and mem_left(jobs, [j, g]) < LOW_MEM:
                return f"GPU first: {g['name']} is queued with room on the card, and with this job it would have {mem_left(jobs, [j, g]):.1f} GB left"
    if j.get('yields') and not j['gpu']:
        g = gpu_reserve(j, jobs)
        if g and mem_left(jobs, [j]) - g < LOW_MEM: return f"yields: {g:.0f} GB of the memory budget are kept for the GPU job of another role (queued, or one ended in the last {GPU_RECENT / 60:.0f} minutes)"
    if j['gpu'] and gpu_plan_free(jobs) < gpu_need(j, jobs) + GPU_MARGIN: return gpu_why(j, jobs)
    if j.get('disk'):   # disk still to be written by this job and by the running jobs, plus a reserve
        need = j['disk'] + sum(x.get('disk', 0) for x in jobs if x['state'] == 'running') + DISK_RESERVE
        if disk_free_gb() < need: return f"disk: {disk_free_gb():.0f} GB free on {DISK}, needs {need:.0f} (its {j['disk']:.0f}, running jobs, {DISK_RESERVE:.0f} reserve)"
    # cores last: a job that also lacks memory or the GPU does not hold the cores back from later jobs (seen 2026-11-17 23:01:
    # a 22 GB job that waited for memory kept 2 free cores idle because its first reason read "cores")
    if len(free_cores(jobs)) < j['cores']: return f"cores: needs {j['cores']}, {len(free_cores(jobs))} free"
    return None


def start(j, jobs):
    limit = 0
    if j.get('quiet'):   # the whole machine, everything else frozen
        j['corelist'] = list(range(NCORES)); j['smt'] = True; limit = QUIET_LIMIT
        freeze_others(jobs)
        with open(Q + '/quiet_last', 'w') as f: f.write(str(now()))
    elif j.get('short'):   # free cores if there are some, else cores of a running job, shared with it: first a job that runs one
        # thread per core (the second thread of its cores is idle), then the job with the most cores
        # 20:50: not on the cores of a --fullroom job after its step aside (late_seconds)
        fc = free_cores(jobs); big = max((x for x in jobs if x['state'] == 'running' and not x.get('short') and not x.get('low') and not ((x.get('fullroom') and x.get('late')) or x.get('noguests')) and x['corelist']), key=lambda x: (not x['smt'], len(x['corelist'])), default=None)
        idle = [c for c in idle_seconds(jobs) if c not in late_seconds(jobs)]; limit = SHORT_LIMIT
        if len(fc) < j['cores'] and idle: j['corelist'] = []; j['_cpus'] = idle[:j['cores'] * (2 if j['smt'] else 1)]   # the idle second threads of memory-bound jobs
        else: j['corelist'] = (fc + (sorted(big['corelist'], reverse=True) if big else []))[:j['cores']]
    elif j.get('low'): j['corelist'] = []; j['_cpus'] = list(j['oncpu']) if j.get('oncpu') else low_cpus(j, jobs)[:j['cores']]
    elif j.get('host'): h = next(x for x in jobs if x['id'] == j['host']); j['corelist'] = []; j['_cpus'] = cpus_of(h['corelist'][:1], True)   # 12:40: shares a core
    elif j.get('idle_cpus'): j['corelist'] = []; j['_cpus'] = list(j['idle_cpus'])   # 13:45: idle second threads
    else: j['corelist'] = card_boost(j, jobs) or free_cores(jobs)[:j['cores']]
    cpus = j.pop('_cpus', None) or job_cpus(j); j['cpus'] = cpus
    if j.get('gshared'): gsrv_start(j)
    unit = f"g2048q-{j['id']}-{j['name']}"
    nt = str(len(cpus) if not (j.get('gshared') and CLIENT_CORES) else 2 * CLIENT_MAX)
    j['env'].setdefault('G2048_QJOB', j['name'])   # 14:15: a script can find its own planner job   # 13:40: a client's pool fits CLIENT_MAX cores, as it grows and shrinks
    env = dict(os.environ, RAYON_NUM_THREADS=nt, OMP_NUM_THREADS=nt, OPENBLAS_NUM_THREADS=nt)
    env.update(j['env'])   # a job may set its own thread count (a duplicate keyword killed the daemon on 2026-11-12)
    code_clear(j); cf = shlex.quote(code_path(j))
    inner = ' '.join(shlex.quote(c) for c in j['cmd']) + (f" >> {shlex.quote(j['out'])}" if j['out'] else '') + f" 2>> {shlex.quote(j['err'])}"
    inner += f"; c=$?; echo $c > {cf}.tmp && mv -f {cf}.tmp {cf}; [ $c -gt 128 ] && [ $c -lt 160 ] && kill -s $((c-128)) $$; exit $c"   # 2026-11-27: cand68
    cmd = ['systemd-run', '--user', '--scope', '--quiet', f'--unit={unit}']   # no --collect: a failed scope stays readable until finish() has asked why
    if not j['nocap']: cmd += ['-p', f"MemoryMax={int(j['ram'] * 1024)}M", '-p', 'MemorySwapMax=0']
    cmd += ['--', 'nice', '-n', '10' if j.get('host') or j.get('idle_cpus') else '5' if j.get('short') else str(LOW_NICE) if j.get('low') else '19' if j.get('filler') else '10', 'taskset', '-c', ','.join(map(str, cpus))]
    # 2026-11-24 00:45: SCHED_IDLE (23:45) is off again. Lean measured about 14% of a thread for a low job beside card clients,
    # whose threads poll the card. Low jobs are back at nice 19 (LOW_NICE) while the cost to the clients is measured.
    if limit: cmd += ['timeout', '-k', '2', f'{limit:.0f}']   # exit code 124 when the limit is reached
    cmd += ['bash', '-c', inner]
    p = subprocess.Popen(cmd, cwd=j['cwd'], env=env, start_new_session=True, stdin=subprocess.DEVNULL, stdout=open(Q + '/daemon.log', 'a'), stderr=subprocess.STDOUT)
    if j.get('gshared'): j['gshape'] = gshape(j)
    j.update(state='running', pid=p.pid, unit=unit, started=now(), cgroup=None, cpu=0.0, peak=0.0, util=0.0, oom=0, mem=0.0, share_ok=None, share_bad=None, gshare_ok=None, gshare_bad=None)
    for _ in range(30):   # the scope exists once systemd has moved the process into it
        time.sleep(0.1)
        try:
            c = open(f'/proc/{p.pid}/cgroup').read().strip().split('::')[1]
            if unit in c: j['cgroup'] = '/sys/fs/cgroup' + c; break
        except OSError: break
    return p


def finish(j, code, ru):
    if j.pop('requeue', None):   # stopped by make_room: back to the queue, the launcher keeps waiting for it
        print(f"{time.strftime('%m-%d %H:%M:%S')} requeue {j['name']} after {hms(now() - j['started'])} (it yielded to a GPU job)", flush=True)
        try: subprocess.run(['systemctl', '--user', 'reset-failed', j['unit'] + '.scope'], capture_output=True, timeout=10)
        except Exception: pass
        for k in ('pid', 'unit', 'cgroup', 'code', 'note', 'gpu_real', 'gpu_warned', 'paused', 'pcores', 'boost', 'drain', 'host', 'idle_cpus', '_pc', '_pc_t', 'wk_h', 'wk_max', 'wk_cores', 'strag_k'): j.pop(k, None)
        j.update(state='queued', corelist=[], cpus=[], yielded=j.get('yielded', 0) + 1); return
    j['ended'] = now(); wall = j['ended'] - j['started']
    cpu = (ru.ru_utime + ru.ru_stime) if ru else j.get('cpu', 0.0)
    cpu = max(cpu, j.get('cpu', 0.0))
    j.update(state='done' if code == 0 else 'failed', code=code, wall=wall, cpu=cpu)
    if code != 0 and j.get('unit') and not j.get('note'):
        # a job that dies between two ticks leaves no sample: ask systemd for the scope's result and peak, then clear it
        time.sleep(0.5)
        try:
            r = dict(l.split('=', 1) for l in subprocess.run(['systemctl', '--user', 'show', j['unit'] + '.scope', '-p', 'Result', '-p', 'MemoryPeak'],
                                                             capture_output=True, text=True, timeout=10).stdout.splitlines() if '=' in l)
            if r.get('Result') == 'oom-kill': j['oom'] = 1
            if r.get('MemoryPeak', '').isdigit(): j['peak'] = max(j.get('peak', 0.0), int(r['MemoryPeak']) / 2**30)
            subprocess.run(['systemctl', '--user', 'reset-failed', j['unit'] + '.scope'], capture_output=True, timeout=10)
        except Exception: pass
    if j.get('oom'): j['note'] = 'killed at its memory cap'
    if code is None and not j.get('note'): j['note'] = '(no status file; the daemon could not read its code)'   # 2026-11-27: cand68
    if code == 124 and (j.get('short') or j.get('quiet')): j['note'] = f"killed at the time limit of its lane ({SHORT_LIMIT if j.get('short') else QUIET_LIMIT:.0f} s)"
    if j.get('quiet'): thaw_all()
    # 2026-11-22 10:50 (the coordinator): a job killed at its cap, killed by a signal that the planner did not send, or that
    # failed with nobody waiting for it stays in the ALARM line until its owner clears it (q.py ack NAME | ROLE | all)
    why = None
    if j.get('oom'): why = f"killed at its {j['ram']:.0f} GB cap"
    elif code is not None and code < 0 and -code not in (2, 15) and not j.get('stopped') and j.get('note') != 'cancelled': why = f"killed by signal {-code}"   # TERM and INT are how owners stop their own jobs"
    elif code not in (0, None) and waiter_gone(j) and not j.get('stopped') and j.get('note') != 'cancelled': why = f"failed with exit {code}, its qrun was gone"
    if why:
        j['fail_alarm'] = why
        print(f"{time.strftime('%m-%d %H:%M:%S')} FAILED {j['name']}: {why} after {hms(wall)} (in the ALARM line until q.py ack {j['name']})", flush=True)
    rec = {k: j.get(k) for k in ('name', 'kind', 'cores', 'smt', 'ram', 'gpu', 'code', 'note')}
    if 'rpeak' in j: rec.update(rpeak_gb=round(j['rpeak'], 2), mkey=mem_key(j))   # 23:25: real peaks for learned declarations
    if j.get('gshared') and j.get('gshare_ok') and j.get('gpu_real'): rec.update(gpu_peak=j['gpu_real'], gkey=j['gshared'][0], mkey=mem_key(j), gshape=oshape(j))   # 02:25: learned client card size
    rec.update(wall_s=round(wall), cpu_s=round(cpu), peak_gb=round(j.get('peak', 0.0), 2), threads=len(j['cpus']),
               eff=round(cpu / max(wall * len(j['cpus']), 1e-9), 2), start=time.strftime('%Y-%m-%d %H:%M', time.localtime(j['started'])), cmd=' '.join(j['cmd'])[:300])
    try:
        with open(Q + '/ledger.jsonl', 'a') as f: f.write(json.dumps(rec) + '\n')
    except OSError as e: print(f"{time.strftime('%m-%d %H:%M:%S')} the ledger line of {j['name']} could not be written ({e})", flush=True)
    for k in ('_pc', '_pc_t', 'wk_h'): j.pop(k, None)
    mark_done(j, UNKNOWN_CODE if code is None else code); code_clear(j)
    print(f"{time.strftime('%m-%d %H:%M:%S')} end {j['name']}: {'exit code unknown' if code is None else f'exit {code}'}, wall {hms(wall)}, cpu {hms(cpu)}, peak {j.get('peak', 0):.1f} GB {j.get('note', '')}", flush=True)


def daemon():
    sys.stdout = SafeOut(sys.stdout); sys.stderr = SafeOut(sys.stderr)
    lk = open(Q + '/daemon.lock', 'w')
    try: fcntl.flock(lk, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except OSError: sys.exit('a daemon is already running')
    lk.write(str(os.getpid())); lk.flush()
    thaw_all()   # a daemon that died inside a benchmark window left frozen jobs
    # job id -> pid of the jobs that are children of this process (after `q.py reload` the process is the same, so the
    # jobs started before the reload are still its children and their exit codes are still read)
    with Lock(): procs = {j['id']: j['pid'] for j in load() if j['state'] == 'running' and not j.get('external') and ppid_of(j.get('pid', 0)) == os.getpid()}
    reload = []
    signal.signal(signal.SIGHUP, lambda *a: reload.append(1))
    def stop(*a): thaw_all(); sys.exit(0)
    signal.signal(signal.SIGTERM, stop); signal.signal(signal.SIGINT, stop)
    with open(Q + '/daemon.caps', 'w') as f: f.write(f'{os.getpid()} reload')
    # The daemon sleeps until something happens: a client changed the queue (a byte in the wake fifo) or a job of its
    # own ended (SIGCHLD, seen through the wake-up pipe). TICK is only the fallback (adopted jobs, memory that frees up).
    # Before 2026-11-17 21:00 it slept 10 s between plans: a 4 s job took 18 s through runs/qrun.sh.
    try: os.unlink(WAKE)
    except FileNotFoundError: pass
    os.mkfifo(WAKE); ws = os.open(WAKE, os.O_RDWR | os.O_NONBLOCK)
    pr, pw = os.pipe(); os.set_blocking(pr, False); os.set_blocking(pw, False)
    signal.signal(signal.SIGCHLD, lambda *a: None); signal.set_wakeup_fd(pw, warn_on_full_buffer=False)
    def drain():
        for fd in (ws, pr):
            try:
                while os.read(fd, 4096): pass
            except OSError: pass
    def child_ended():
        for pid in procs.values():
            try:
                if os.waitid(os.P_PID, pid, os.WEXITED | os.WNOHANG | os.WNOWAIT) is not None: return True
            except ChildProcessError: return True
        return False
    print(f"{time.strftime('%m-%d %H:%M:%S')} daemon {os.getpid()} starts", flush=True)
    scratch_t = 0.0; pending = None   # pending: the state of the queue after a save that failed
    util_t = 0.0; cpu_prev = {}
    while True:
        if now() - scratch_t > (60 if sys_free_gb() < 2 * SYS_RESERVE else SCRATCH_EVERY): scratch_t = now(); scratch_measure()
        jobs = None
        try:
            with Lock():
                jobs = load() if pending is None else merge_pending(load(), pending)
                for j in jobs:   # ends that could not be written (a full disk) are written now
                    if 'markcode' in j: mark_done(j, j['markcode'])
                for j in jobs:
                    if j['state'] != 'running': continue
                    s = cg_read(j); t = now()
                    c = s[0] if s else proc_cpu(j['pid']) if j.get('external') else j.get('cpu', 0.0)
                    if j.get('t_last') and c >= j.get('cpu', 0.0): j['util'] = (c - j.get('cpu', 0.0)) / max(t - j['t_last'], 1e-9) / max(len(j['cpus']), 1)
                    j['cpu'] = max(c, j.get('cpu', 0.0)); j['t_last'] = t
                    if s and not j.get('external'): wk_sample(j, t)   # 2026-11-25 22:25: busy worker processes (straggle_tick)
                    if s:
                        if 'peak_t' not in j or s[2] > j.get('peak', 0.0) + 0.05: j['peak_t'] = t   # guard (1): when the peak last grew
                        j['mem'], j['peak'], j['oom'] = s[1], max(s[2], j.get('peak', 0.0)), s[3]
                        # 09:00: real memory (no read cache) and its peak; the growth room works on these
                        if 'rpeak_t' not in j:   # first sample (a job from before 09:00 too): its real peak estimated as the peak less today's cache
                            j['rpeak'] = max(s[4], j.get('peak', 0.0) - max(0.0, s[1] - s[4])); j['rpeak_t'] = j.get('peak_t', t)
                        elif s[4] > j.get('rpeak', 0.0) + 0.05: j['rpeak_t'] = t
                        j['rmem'] = s[4]; j['rpeak'] = max(s[4], j.get('rpeak', 0.0))
                        j['amem'] = s[5]; j['apeak'] = max(s[5], j.get('apeak', 0.0)); j.setdefault('apeak_t0', t)
                        # 06:20: the recent real memory, in two buckets of PEAK_STABLE seconds (a load peak drops out after one full bucket)
                        if t - j.get('w_t', 0) > PEAK_STABLE:
                            if 'w_t' in j: j['wmax0'] = j.get('wmax', 0.0)
                            j['w_t'] = t; j['wmax'] = s[4]
                        else: j['wmax'] = max(j.get('wmax', 0.0), s[4])
                    cp = procs.get(j['id'])
                    if cp is not None:
                        try: pid, st, ru = os.wait4(cp, os.WNOHANG); ec = os.waitstatus_to_exitcode(st) if pid else None
                        # 2026-11-27 (cand68): a child reaped elsewhere (subprocess's own cleanup of a dropped Popen reaps it at the
                        # next subprocess call) was recorded "exit 0" whatever its code. Its status file has the code
                        except ChildProcessError: pid, ru = cp, None; ec = j['code'] if j.get('code') is not None else code_read(j)
                        if pid: finish(j, ec, ru); del procs[j['id']]; give_back(j, jobs)
                    elif not alive(j['pid']):   # adopted, or started by an earlier daemon: the code its bash wrote (cand68)
                        if j.get('code') is not None: c = j['code']   # q.py cancel set it
                        elif j.get('external'): c = 0   # an adopted process has no status file: done when it ends, as before
                        else:
                            c = code_read(j)
                        finish(j, c, None); give_back(j, jobs)
                give_back(None, jobs)   # a borrower that was cancelled or lost: its cores go back too
                gpu_check(jobs)         # what the running jobs hold on the GPU against what they declared
                gsrv_reap(jobs)         # a shared-weight server without clients for GSRV_IDLE s is stopped
                gshare_check(jobs)      # a shared-weight client counts in full until it proves its share
                ensure_d8(jobs)         # one d8 filler stays alive while runs/q/d8_keep exists
                client_cores(jobs)      # shared-weight card clients on CLIENT_CORES core
                drain_watch(jobs)       # 01:10: a hold or drain that keeps the card low too long is dropped
                card_drain(jobs)        # lower-value shared clients stop at a segment end for a waiting --oldbin card job
                if any(x.get('gshared') and x['state'] == 'running' for x in jobs): card_util()   # card use samples for the third-client gate
                share_check(jobs)       # a declared share must be a mapping of the shared copy
                sync_parked(jobs)       # a parked job follows its host, or takes a free core when the host has ended
                fillers_give_back(jobs) # a job that gave cores to a claim takes them back from fillers first
                emergency_stop(jobs)    # 18:47: under 2.5 GB beside a --fullroom job, everything else stops
                reserve_clear(jobs)     # 18:20: d4 fillers leave while a reserved head waits
                stepaside(jobs)         # 17:35: card fillers leave before a --fullroom job's late peak
                if mem_avail_gb() < CARD_STOP_AVAIL: card_mem_stop(jobs)   # 17:25: card fillers stop, before any pause or critical stop
                if mem_avail_gb() < LOW_MEM: low_memory(jobs)   # guard (2): pause a filler a plan
                # 17:25: no critical stop while filler stops are landing (their memory comes back within seconds)
                if mem_avail_gb() < RELAX_STOP: relax_brake(jobs)   # cand72: the newest relaxed start goes first, before any heavy job
                if mem_avail_gb() < MEM_CRIT and not stops_in_flight(jobs): mem_critical(jobs)   # 23:05: the last guard of the measured-peak count
                for j in jobs:          # a queued job whose qrun is gone has nobody to read its result
                    if j['state'] == 'queued' and waiter_gone(j):
                        j['state'] = 'cancelled'; j['note'] = 'its waiter (qrun) is gone'; mark_done(j, 143)
                        print(f"{time.strftime('%m-%d %H:%M:%S')} drop {j['name']}: the qrun that waited for it is gone", flush=True)
                if os.path.exists(Q + '/frozen.json') and not quiet_running(jobs): thaw_all()   # no window is open: nothing may stay frozen
                share_tick(jobs)   # 12:40: shares whose guest or host stopped
                straggle_tick(jobs)   # 2026-11-25 22:25: jobs whose workers ended (log only)
                resume_fillers(jobs, card_only=True)   # 09:52: a paused card filler takes a freed core before the queue does
                regrow(jobs, first=True)   # cand73: a job that gave cores to a claim takes them back before queued jobs of its value or less
                first = None   # a job that has waited AGE seconds for cores: no later job takes cores before it
                # cand72: the first job that waits for cores, whatever its age. A job of strictly lower value does not take cores
                # before it, unless it is predicted to end before that job can start (backfill_ok). Seen in the model of tonight:
                # closure E (value 57, 3.9 h, 2 cores) took the two free cores in the first 120 s of the carry solve's wait (value
                # 60, 4 cores), and the carry solve then started 50 minutes later
                vfirst = None
                gpu_heavy = None   # a heavy GPU job that waits with room on the card: no heavy CPU job starts before it
                # fair shares (2026-11-18 00:55): among equal values, the job of the role (kind: tech, net, speed) that holds the
                # fewest cores now goes first, then the oldest. Seen at 00:52: one role held all 8 cores with three jobs while the
                # GPU job of another role and a 1-core job waited, the GPU idle.
                held = held_cores(jobs)
                # among equal values a GPU job goes first (2026-11-21 15:41: a 40-minute CPU job took the heavy slot by its older id while two
                # GPU jobs waited and the card idled)
                ch = card_hours(jobs)   # 04:20: at equal value, the card goes to the role with the least decayed card use (CARD_HALF_H)
                for j in sorted((x for x in jobs if x['state'] == 'queued'), key=lambda x: (bool(x.get('filler')), -x['value'], not x.get('gpu'), ch.get(x.get('kind'), 0.0) if cardmib(x) >= CARD_MIN_GPU else held.get(x.get('kind'), 0), x['id'])):
                    r = why_not(j, jobs); claimed = False
                    # the heavy slot goes to a waiting GPU job first (2026-11-21 15:41: a 9 GB CPU job took it in the plan where
                    # the GPU jobs ahead of it waited a moment for the cores of a job that was stopping)
                    if r is None and not j['gpu'] and j['ram'] > HEAVY and gpu_heavy: r = f"heavy: the GPU job {gpu_heavy} goes first"
                    # a heavy GPU job that the memory check blocks stops d8 fillers until it fits (17:20, the coordinator)
                    if r and j['gpu'] and j['ram'] > HEAVY and not j.get('filler') and (r.startswith('memory') or r.startswith('heavy: beside')) and gpu_plan_free(jobs) >= gpu_need(j, jobs) + GPU_MARGIN and d8_make_room(j, jobs): r = why_not(j, jobs)
                    if r and j['gpu'] and j['ram'] > HEAVY and not gpu_heavy and r.startswith(('cores', 'memory', 'reserved')) and gpu_plan_free(jobs) >= gpu_need(j, jobs) + GPU_MARGIN: gpu_heavy = j['name']
                    # 10:50: a card filler that waits only for a core takes back a boost core of a running client (one more client is
                    # about 20% of the card, a second core of a client much less; architecture's SM sampling 10:28 to 10:45)
                    if r and card_filler(j) and r.startswith('cores') and gpu_plan_free(jobs) >= gpu_need(j, jobs) + GPU_MARGIN and unboost(j['cores'], jobs, f"{j['name']} (a card client)"): held = held_cores(jobs); r = why_not(j, jobs)
                    # 14:12: also when it waits only because a job waits for cores or its lent cores (a share takes no core; 14:09 to
                    # 14:11 all three card fillers waited on "lent cores back" with the cores full, and the card read 23%)
                    # 2026-11-24 19:50 (the coordinator: architecture's store-advisor smoke test, a v25 client of 3 GB, gets the card
                    # slot beside the union): a card client that is not a filler takes the same places (a shared core, idle second
                    # threads); a client uses about 20% of a thread
                    if r and card_client(j) and (r.startswith('cores') or r == 'filler: a job waits for its lent cores back' or (r.startswith('filler: ') and r.endswith(' waits for cores'))) \
                            and gpu_plan_free(jobs) >= gpu_need(j, jobs) + GPU_MARGIN and heavy_block(j, jobs) is None and not reserve_gate(j, jobs) and mem_left(jobs, [j]) >= low_for(j, jobs):
                        h = share_host(j, jobs)
                        if h: j['host'] = h['id']; r = None   # 12:40: it shares the core of h (share_host, share_begin)
                        else:   # 13:45: else two idle second threads of a one-thread-per-core job (the union solve at --smt 0)
                            idle = [c for c in idle_seconds(jobs) if c not in {c for x in jobs if x['state'] == 'running' and x.get('idle_cpus') for c in x['cpus']}]
                            if len(idle) < 2: idle += [c for c in spare_seconds(jobs) if c not in idle]   # 19:35: the thread a --spare job leaves out
                            if len(idle) < 2: idle += [c for c in guest_seconds(jobs) if c not in idle]   # 2026-11-24 19:05: share the threads of a nice 19 low job
                            if len(idle) >= 2: j['idle_cpus'] = idle[:2]; r = None
                            elif len(idle) == 1: j['idle_cpus'] = idle[:1]; r = None   # 2026-11-24 19:00: one thread still drives the card (18:58: cpu 15 free, card 0%)
                            elif (ci := card_idle(jobs)) and ci[0] > CARD_GUEST_AFTER and (gh := guest_host(jobs)):
                                # 2026-11-25 18:20 (the coordinator): the card never idles while a card job is queued. After
                                # CARD_GUEST_AFTER s the client runs as a guest on one thread of the running job of least use (a
                                # client uses about 25% of a thread); it moves to a free core when one frees (gpu_tick, idle_cpus)
                                j['idle_cpus'] = [gh[1]]; r = None
                                print(f"{time.strftime('%m-%d %H:%M:%S')} card guest: the card idled {ci[0] / 60:.0f} min; card client {j['name']} runs on cpu {gh[1]} of {gh[0]['name']} ({gh[0].get('util', 1.0):.0%} of its threads in use{', --timed' if gh[0].get('timed') else ''})", flush=True)
                    # 2026-11-24 19:50: a --low job set --realmem (one the coordinator placed in the union's early window: Lean's
                    # math_1124_193553) that waits only for memory, with its idle threads free, makes yielding fillers give way
                    # like a normal job. Real memory beside the union fits it or the card client, not both, until Lean's other
                    # low jobs end; by value (56 against 20) the low job goes first and the client comes back after.
                    if r and j.get('low') and j.get('realmem') and not j.get('filler') and r.startswith('memory') and len(idle_seconds(jobs)) >= j['cores'] and evict_fillers(j, jobs): pass
                    # fillers give way (top of the file): cores by a pause, memory and the GPU by a stop of those that yield
                    if r and not j.get('filler') and not (j.get('short') or j.get('quiet') or j.get('low')):
                        if r.startswith('cores') and (pause_fillers(j['cores'] - len(free_cores(jobs)), jobs, j['name']) or unboost(j['cores'], jobs, j['name']) or gather_cores(j, jobs) or ((j['cores'] >= CARD_STEP_CORES or all(backfill_ok(j, w, jobs) for w in (first, vfirst) if w and w != j['name'] and (w == first or eff_value(next((x for x in jobs if x['name'] == w), j)) > eff_value(j)))) and card_step_off(j, jobs))): held = held_cores(jobs); r = why_not(j, jobs)
                        elif r.startswith('memory') and evict_fillers(j, jobs): pass
                        elif r.startswith('heavy: beside') and heavy_make_room(j, jobs): pass   # 10:55
                        elif r.startswith(('memory', 'heavy: beside')) and cpu_make_room(j, jobs): pass   # 02:15: d4 fillers make room for a CPU job, after the card
                        elif r.startswith('GPU:') and evict_fillers(j, jobs, gpu=True): pass
                    if r and r.startswith('memory') and j['gpu'] and not j.get('yields') and gpu_plan_free(jobs) >= gpu_need(j, jobs) + GPU_MARGIN: make_room(j, jobs)
                    # the floors and the GPU (top of the file): a job that asks for the GPU while the GPU has room takes its cores at
                    # once; a job whose role holds less than its floor takes them after CLAIM_AFTER seconds, up to the floor
                    # 2026-11-22 20:15: no floor claim for a filler. Seen 20:14: tech_1122_191600 gave core 7 to net_d4_709001 and took it back every 5 s
                    if r and r.startswith('cores') and not j.get('short') and not j.get('quiet') and not j.get('low') and not j.get('filler'):
                        need = j['cores'] - len(free_cores(jobs)); k = j.get('kind')
                        # 18:20: the reserved head claims too (its role may have no floor: math), from the roles above their floor
                        # (the union needs 7 cores and tech_1123_215103, value 52, holds 2 of the other 8 for good)
                        vj = next((x for x in jobs if x['name'] == vfirst), None) if vfirst else None
                        top = vfirst is None and now() - j['added'] > AGE   # cand80: the first job that waits for cores in this plan
                        if (j['gpu'] or (need <= FLOOR.get(k, 0) - held.get(k, 0) and now() - j['added'] > CLAIM_AFTER) or (j.get('reserve') and reserved_head(jobs) is j and now() - j['added'] > CLAIM_AFTER) or top) and claim(j, jobs): held = held_cores(jobs); r = why_not(j, jobs); claimed = r is None
                    # a role without any core that has waited long enough borrows cores (see the top of the file)
                    if r and r.startswith('cores') and not j.get('short') and not j.get('quiet') and not j.get('filler') and held.get(j.get('kind'), 0) == 0 and now() - j['added'] > LOAN_AFTER and all(backfill_ok(j, w, jobs) for w in (first, vfirst) if w and w != j['name'] and (w == first or eff_value(next((x for x in jobs if x['name'] == w), j)) > eff_value(j))) and lend(j, jobs, held):
                        held = held_cores(jobs); r = why_not(j, jobs); claimed = r is None
                        if r is not None: give_back(j, jobs); held = held_cores(jobs)
                    # cand79: two one-thread jobs on one core
                    if r and r.startswith('cores') and now() - j['added'] > PACK_AFTER:
                        pk = pack_thread(j, jobs)
                        if pk is not None:
                            j['idle_cpus'] = [pk[0]]; j['pack'] = pk[1]['id']; r = None; claimed = True
                            print(f"{time.strftime('%m-%d %H:%M:%S')} pack: {j['name']} (value {j['value']:g}) runs on cpu {pk[0]}, the second thread of core {pk[0] // 2} of {pk[1]['name']} (value {pk[1]['value']:g}, {pk[1].get('cpu', 0.0) / max(now() - pk[1].get('started', now()), 1e-9) / 2:.0%} of its two threads in use over {hms(now() - pk[1].get('started', now()))})", flush=True)
                    # GPU first beats the starvation rule (2026-11-20 03:25): seen at 03:22, a GPU job of 2 cores waited behind a CPU job
                    # of 3 cores that had waited 120 s, with 2 cores free and the GPU idle. A GPU job that fits starts now.
                    if r is None and first and not claimed and not j.get('short') and not j.get('quiet') and not j['gpu'] and not j.get('filler') and backfill_ok(j, first, jobs):
                        fj = next(x for x in jobs if x['name'] == first); ts = [t for t in (shadow_time(fj, jobs), mem_shadow(fj, jobs) if (fj.get('wait') or '').startswith('heavy:') else None) if t is not None]
                        print(f"{time.strftime('%m-%d %H:%M:%S')} backfill {j['name']}: predicted {est_wall(j):.0f} s, ends before {first} could start ({time.strftime('%H:%M', time.localtime(max(ts))) if ts else 'on cores beyond its own'})", flush=True)
                    elif r is None and first and not claimed and not j.get('short') and not j.get('quiet') and not j['gpu'] and not j.get('filler'): r = f'{first} has waited more than {AGE:.0f} s for cores and goes first'   # 23:20: a filler backfills (it is paused when the first job's cores come free)
                    if r is None and vfirst and vfirst != first and not claimed and not j.get('short') and not j.get('quiet') and not j.get('low') and not j['gpu'] and not j.get('filler'):
                        vj = next((x for x in jobs if x['name'] == vfirst), None)
                        if vj is not None and eff_value(j) < eff_value(vj) and not backfill_ok(j, vfirst, jobs):
                            r = f"value order: {vfirst} (value {vj['value']:.0f}) waits for cores and goes before this job (value {j['value']:.0f})"
                    if r and r.startswith('cores') and not first and now() - j['added'] > AGE: first = j['name']
                    if r and r.startswith('cores') and not vfirst and not j.get('short') and not j.get('quiet') and not j.get('low') and not j['gpu'] and not j.get('filler'): vfirst = j['name']
                    if r and r.startswith('heavy:') and not first and heavy_reserve(j, jobs): first = j['name']   # 2026-11-26 02:20
                    RESERVED['name'] = first
                    j['wait'] = r
                    if r is None and j.get('gshared') and not j.get('filler') and any(x['state'] == 'running' and x.get('gshared') and x.get('filler') and not x.get('requeue') for x in jobs) and card_util()[0] >= CARD_THIRD:
                        evict_fillers(j, jobs, gpu=True)   # 01:13: a card filler gives the card back to a normal client
                    if r is None:
                        j.pop('relaxed', None)
                        if not j.get('filler') and not j.get('short') and not j.get('quiet') and strict_fails(j, jobs):
                            j['relaxed'] = True
                            print(f"{time.strftime('%m-%d %H:%M:%S')} relaxed start {j['name']}: counted at {learned(j, jobs):.1f} of {j['ram']:g} GB, {mem_left(jobs, [j]):.1f} GB left in the formula (floor {low_for(j, jobs):g}), {mem_avail_gb():.1f} GB available, rooms {room_total(jobs, growth_room, [j]):.1f} GB pooled", flush=True)
                        procs[j['id']] = start(j, jobs).pid; held[j.get('kind')] = held.get(j.get('kind'), 0) + len(j['corelist'])
                        print(f"{time.strftime('%m-%d %H:%M:%S')} start {j['name']}: cores {j['corelist']} cpus {j['cpus']}, {j['ram']:.0f} GB, gpu {j['gpu']} MiB, pid {j['pid']}", flush=True)
                        if j.get('hbf'): print(f"{time.strftime('%m-%d %H:%M:%S')} heavy backfill: {j['name']} ({est_wall(j):.0f} s) passes {j['hbf']}, which waits on memory", flush=True)
                        if j.get('host'): share_begin(j, next(x for x in jobs if x['id'] == j['host']), jobs)
                regrow(jobs)
                for x in [x for x in jobs if x.get('paused') and is_d4(x)]: requeue_d4(x, jobs, 'its frozen memory')   # 23:30
                resume_fillers(jobs)
                if now() - util_t > UTIL_EVERY: util_t = now(); util_sample(jobs, cpu_prev)
                pending = None if save(jobs) else jobs   # a failed write: this state is the truth until it is written
        except Exception:   # one plan failed (a full disk, a file that vanished): log it, keep the state, plan again
            import traceback; print(f"{time.strftime('%m-%d %H:%M:%S')} a plan failed and the daemon goes on:\n{traceback.format_exc()}", flush=True)
            if jobs is not None: pending = jobs
            time.sleep(1)
        # helper processes of the plan itself (nvidia-smi, systemctl) also raise SIGCHLD: empty the pipe, then look at the jobs
        try:
            while os.read(pr, 4096): pass
        except OSError: pass
        if reload:   # same process, new code: the jobs stay children of this process
            print(f"{time.strftime('%m-%d %H:%M:%S')} daemon {os.getpid()} reloads", flush=True)
            fcntl.flock(lk, fcntl.LOCK_UN); lk.close()
            os.execv(sys.executable, [sys.executable, os.path.abspath(__file__), 'daemon'])
        if child_ended(): continue
        try: select.select([ws, pr], [], [], TICK)
        except InterruptedError: pass
        drain()


def parse(args, flags, lists=()):
    """tiny option parser: returns (options, rest after --)"""
    o = {k: [] for k in lists}; rest = []; i = 0
    while i < len(args):
        a = args[i]
        if a == '--': rest = args[i + 1:]; break
        k = a.lstrip('-')
        if k in flags: o[k] = True; i += 1
        elif k in lists: o[k].append(args[i + 1]); i += 2
        elif a.startswith('--'): o[k] = args[i + 1]; i += 2
        else: o.setdefault('_', []).append(a); i += 1
    return o, rest


def shared_opt(v, ram):
    if not v: return None
    k, _, g = v.rpartition(':'); assert k and float(g) > 0, '--shared KEY:GB, for example f94:6'
    assert float(g) <= float(ram), '--shared: the shared GB are part of the declared memory (--ram), so not more than it'
    return [k, float(g)]
def new_job(jobs, name, o):
    # no job runs without its memory cap (2026-11-19 21:03, the coordinator's rule, after a check queued with --nocap held 12.7 GB on
    # an 8 GB declaration and the machine fell to 1.5 GB available): declare what the job takes
    assert not o.get('nocap'), '--nocap is refused since 2026-11-19 21:03: declare the memory the job takes (--ram), it is its cap'
    assert all(x['name'] != name or x['state'] in ('done', 'failed', 'cancelled') for x in jobs), f'a job named {name} is queued or running'
    o['smt'] = not o.get('membound')   # both threads of every core unless the job says it is bound by memory
    if o.get('quiet'): o['cores'] = NCORES; o['smt'] = True
    if o.get('short'): assert int(o['cores']) <= SHORT_CORES, f'the fast lane gives at most {SHORT_CORES} cores (4 threads with --smt); a longer or wider run goes without --short'
    return dict(id=max([x['id'] for x in jobs], default=0) + 1, name=name, kind=o.get('kind', name), cores=int(o['cores']), smt=bool(o.get('smt')), short=bool(o.get('short')), quiet=bool(o.get('quiet')), low=bool(o.get('low')), membound=bool(o.get('membound')),
                ram=float(o['ram']), gpu=int(o.get('gpu', 0)), disk=float(o.get('disk', 0)), value=float(o.get('value', 50)), est=float(o.get('est', 0)), after=o.get('after', []), nocap=bool(o.get('nocap')), timed=bool(o.get('timed')), yields=bool(o.get('yield')), filler=bool(o.get('filler')), shared=shared_opt(o.get('shared'), o['ram']), gshared=gshared_opt(o.get('gshared')), oldbin=bool(o.get('oldbin')),
                env=dict(e.split('=', 1) for e in o.get('env', [])), cwd=o.get('cwd', ROOT), added=now(), state='queued', corelist=[], cpus=[])


def main():
    a = sys.argv[1:]
    if not a: sys.exit(__doc__)
    if a[0] == 'daemon': return daemon()
    if a[0] == 'start':   # any role: start the daemon in the background if none runs
        try: pid = int(open(Q + '/daemon.lock').read() or 0)
        except (OSError, ValueError): pid = 0
        lk = open(Q + '/daemon.lock', 'a')
        try: fcntl.flock(lk, fcntl.LOCK_EX | fcntl.LOCK_NB); held = False
        except OSError: held = True
        lk.close()
        if held: print(f'the daemon runs already (pid {pid})'); return
        p = subprocess.Popen([sys.executable, os.path.abspath(__file__), 'daemon'], stdin=subprocess.DEVNULL, stdout=open(Q + '/daemon.log', 'a'), stderr=subprocess.STDOUT, start_new_session=True, cwd=ROOT)
        time.sleep(1.0); print(f"daemon started (pid {p.pid}); it takes the running jobs back. Log: {Q}/daemon.log" if p.poll() is None else f"the daemon did not start: see {Q}/daemon.log"); return
    if a[0] == 'reload':
        try: pid, caps = open(Q + '/daemon.caps').read().split(None, 1)
        except OSError: sys.exit('no daemon that can reload (start one with: nohup setsid python3 runs/q.py daemon >> runs/q/daemon.log 2>&1 &)')
        if not alive(int(pid)) or 'reload' not in caps: sys.exit('no daemon that can reload')
        os.kill(int(pid), signal.SIGHUP); print(f'daemon {pid} reloads'); return
    if a[0] == 'add':
        o, cmd = parse(a[2:], {'smt', 'membound', 'low', 'nocap', 'mark', 'short', 'quiet', 'timed', 'yield', 'filler', 'oldbin'}, ('after', 'env')); assert cmd, 'no command after --'
        assert not (o.get('filler') and (o.get('short') or o.get('quiet'))), '--filler is for long work: not with --short or --quiet'
        with Lock():
            jobs = load(); j = new_job(jobs, a[1], o)
            j.update(cmd=cmd, out=o.get('out', ''), err=o.get('err', f"{Q}/{j['id']}-{a[1]}.err"), mark=bool(o.get('mark'))); jobs.append(j)
            if j['mark']: j['waiter'] = [os.getppid(), pstart(os.getppid())]   # the qrun that waits for it (a queued job whose waiter is gone is dropped)
            if not save(jobs): sys.exit('the queue could not be written (is the disk full?): the job is NOT queued')
        wake_daemon()
        print(f"queued {a[1]} (id {j['id']}){' in the fast lane' if j['short'] else ' as a benchmark window' if j['quiet'] else ''}: {j['cores']} cores{' with both threads' if j['smt'] else ''}, {j['ram']:.0f} GB, gpu {j['gpu']} MiB, value {j['value']:.0f}")
    elif a[0] == 'adopt':
        o, _ = parse(a[2:], {'smt', 'membound'}, ('after', 'env')); pid = int(o['pid']); assert alive(pid), 'no such process'
        with Lock():
            jobs = load(); j = new_job(jobs, a[1], o); j['corelist'] = free_cores(jobs)[:j['cores']]; assert len(j['corelist']) == j['cores'], 'not enough free cores'
            j['cpus'] = job_cpus(j)
            for p in tree(pid):
                for t in os.listdir(f'/proc/{p}/task'):
                    try: os.sched_setaffinity(int(t), j['cpus'])
                    except OSError: pass
            j.update(state='running', external=True, pid=pid, started=now(), cmd=open(f'/proc/{pid}/cmdline').read().split('\0')[:-1], out='', err=o.get('err', ''), cpu=proc_cpu(pid), peak=0.0)
            jobs.append(j); save(jobs)
        print(f"adopted {a[1]}: pid {pid} and its children pinned to cpus {j['cpus']}")
    elif a[0] == 'set':
        o, _ = parse(a[2:], set(), ())
        with Lock():
            jobs = load(); js = [x for x in jobs if x['name'] == a[1] and x['state'] in ('queued', 'running')]
            assert js, f'no queued or running job named {a[1]}'
            j = js[-1]
            if 'ram' in o: j['ram'] = float(o['ram'])
            if 'value' in o: j['value'] = float(o['value'])
            if 'filler' in o: j['filler'] = o['filler'] not in ('0', 'no', 'false')
            if 'oldbin' in o: j['oldbin'] = o['oldbin'] not in ('0', 'no', 'false')
            if 'reserve' in o: j['reserve'] = o['reserve'] not in ('0', 'no', 'false')   # 13:45: the start window (reserve_gate)
            if 'cores' in o and j['state'] == 'queued':   # 18:32: fewer cores for a queued job; a RAYON_NUM_THREADS=N in its command follows
                n = int(o['cores']); j['cores'] = n
                j['cmd'] = [f'RAYON_NUM_THREADS={n}' if str(c).startswith('RAYON_NUM_THREADS=') else c for c in j['cmd']]
            if 'earlyuntil' in o:   # 19:20: the end of a --fullroom job's early phase, HH:MM today (or tomorrow when past)
                hh, mm = map(int, o['earlyuntil'].split(':')); lt = time.localtime(); t = time.mktime((lt.tm_year, lt.tm_mon, lt.tm_mday, hh, mm, 0, 0, 0, -1))
                j['early_until'] = t if t > now() else t + 86400
            if 'after' in o and j['state'] == 'queued':   # 19:35: start only once these jobs are done (comma list; 'none' clears)
                j['after'] = [] if o['after'] == 'none' else [n for n in o['after'].split(',') if n]
                assert all(any(x['name'] == n for x in jobs) for n in j['after']), 'after: no job of that name'
            if 'stopfor' in o and j['state'] == 'running' and j.get('filler') and j.get('unit'):   # 20:10: yield a running filler to job W now
                w = next(x for x in jobs if x['name'] == o['stopfor'] and x['state'] in ('queued', 'running'))
                j['requeue'] = True; j['yhold'] = (w['id'], now())
                if j.get('paused'): scope_ctl(j, 'thaw')
                subprocess.run(['systemctl', '--user', 'stop', '--no-block', j['unit'] + '.scope'], capture_output=True, timeout=30)
                print(f"{a[1]} is stopped and goes back to the queue: it yields to {w['name']}")
            if 'shrink' in o and j['state'] == 'running':   # 22:25: a running job keeps only its first N cores (straggler release by hand)
                k = int(o['shrink']); assert 1 <= k < len(j['corelist']), f"--shrink: 1 to {len(j['corelist']) - 1} cores"; shrink(j, k)
            if 'emguard' in o: j['emguard'] = o['emguard'] not in ('0', 'no', 'false')   # 22:05: start beside a --fullroom job at its own memory, emergency_stop protects
            if 'oncpu' in o and j['state'] == 'queued':   # 22:05: a --low job runs on these threads (shared with their owner); 'none' clears
                j['oncpu'] = [] if o['oncpu'] == 'none' else [int(c) for c in o['oncpu'].split(',')]
                if j['oncpu']: j['env'].setdefault('RAYON_NUM_THREADS', str(j['cores'])); j['env'].setdefault('OMP_NUM_THREADS', str(j['cores']))
                else:   # 22:35: 'none' also drops the thread counts it set (a card client takes the client thread count again)
                    for k in ('RAYON_NUM_THREADS', 'OMP_NUM_THREADS'):
                        if j['env'].get(k) == str(j['cores']): j['env'].pop(k)
            if 'noguests' in o: j['noguests'] = o['noguests'] not in ('0', 'no', 'false')   # 20:55: only card clients share its cores (late_seconds)
            if 'realmem' in o: j['realmem'] = o['realmem'] not in ('0', 'no', 'false')   # 19:25: heavy_block tests real memory only
            if 'est' in o: j['est'] = float(o['est'])   # 19:20: seconds of wall time from its start
            if 'gpu' in o:   # 2026-11-26 07:15 (the coordinator): card MiB of a queued or running job. A running job is also counted at
                # most at it (gpu_real, the most it was seen to hold, is cut to it; gpu_check raises it again if the job holds more).
                # Seen 07:13: tech_1126_062450 declared 1100, held 1308 at FLIGHT 512 and 686 after its clients moved to FLIGHT 256,
                # and the 622 MiB gap stayed "promised" while four card jobs waited at 63% card use
                g = int(o['gpu']); assert g > 0 or not j.get('gpu'), '--gpu: a card job keeps at least 1 MiB (0 would make it a CPU job)'
                j['gpu'] = g
                if j['state'] == 'running' and j.get('gpu_real', 0) > g: j['gpu_real'] = g
            if 'low' in o and j['state'] == 'queued': j['low'] = o['low'] not in ('0', 'no', 'false')   # 19:20
            if 'emkeep' in o: j['emkeep'] = o['emkeep'] not in ('0', 'no', 'false')   # 18:47: kept by emergency_stop
            if 'lowmem' in o: j['lowmem'] = float(o['lowmem'])   # 18:15: per-job start floor, GB
            if 'fullroom' in o: j['fullroom'] = o['fullroom'] not in ('0', 'no', 'false')   # 17:35: room counted up to the declaration
            if 'early' in o:   # 17:35: GB counted for card fillers before the late peak; 0 ends it and makes the card fillers step aside
                e = float(o['early'])
                if e > 0:   # 18:33: a new early phase also undoes a step aside (its late flag and the holds it put on card fillers)
                    j['early'] = e; j.pop('late', None); j.pop('stepaside', None)
                    for x in jobs:
                        if x.get('memhold') == [j['id']]: x.pop('memhold', None)
                elif j.pop('early', None) is not None or True: j['stepaside'] = True
            if 'smt' in o: j['smt'] = o['smt'] not in ('0', 'no', 'false')
            if 'spare' in o and j['state'] == 'queued': j['spare'] = int(o['spare'])   # 19:35: second threads left to card fillers (job_cpus)
            if ('cores' in o or 'smt' in o or 'spare' in o) and j['state'] == 'queued':   # 19:20: a RAYON_NUM_THREADS=N in the command follows cores and threads per core
                n = j['cores'] * (2 if j['smt'] else 1) - (int(j.get('spare') or 0) if j['smt'] else 0); j['cmd'] = [f'RAYON_NUM_THREADS={n}' if str(c).startswith('RAYON_NUM_THREADS=') else c for c in j['cmd']]
            # 13:45: one thread per core leaves the second threads to card clients   # 2026-11-23: a card job that cannot use the shared server
            if not save(jobs): sys.exit('the queue could not be written (is the disk full?): nothing changed')
        wake_daemon()
        gtxt = f", gpu {j['gpu']} MiB" if 'gpu' in o else ''
        print(f"{a[1]} ({j['state']}): {j['ram']:.1f} GB declared, value {j['value']:.0f}{', filler' if j.get('filler') else ''}{gtxt}" + (' (the memory cap of a running job stays as it was set at its start)' if j['state'] == 'running' and 'ram' in o else ''))
    elif a[0] == 'cancel':
        with Lock():
            jobs = load()
            for j in jobs:
                if j['name'] != a[1] or j['state'] not in ('queued', 'running'): continue
                if j['state'] == 'running':
                    if j.get('external'): sys.exit('an adopted job is not mine to stop: stop it by its PID')
                    if j.get('paused'): scope_ctl(j, 'thaw')
                    subprocess.run(['systemctl', '--user', 'stop', j['unit'] + '.scope']); j['code'] = -15; j['note'] = 'cancelled'
                    print(f"stopped {j['name']} (unit {j['unit']}); the daemon records it at its next tick")
                else: j['state'] = 'cancelled'; mark_done(j, 143); print(f"dropped {j['name']} from the queue")
            save(jobs)
        wake_daemon()
    elif a[0] == 'ack':   # clear FAILED entries of the ALARM line: a job name, a role, or all
        assert len(a) > 1, 'q.py ack NAME | ROLE | all'
        with Lock():
            jobs = load(); n = 0
            for x in jobs:
                if x.get('fail_alarm') and not x.get('acked') and (a[1] in ('all', x['name'], x.get('kind')) or x['name'].startswith(a[1])): x['acked'] = True; n += 1
            if not save(jobs): sys.exit('the queue could not be written (is the disk full?): nothing changed')
        print(f"cleared {n} FAILED entr{'y' if n == 1 else 'ies'}")
    elif a[0] == 'util' and len(a) > 1 and a[1] == 'hours': util_hours(float(a[2]) if len(a) > 2 else 24)
    elif a[0] == 'util': util_report(float(a[1]) if len(a) > 1 else 24)
    elif a[0] == 'history': history_report(float(a[1]) if len(a) > 1 else 24)
    elif a[0] == 'alarm':
        with Lock(): jobs = load()
        t = alarm_text(jobs)
        if t: print(t.rstrip(' |'))
    elif a[0] == 'ledger':
        try: rows = [json.loads(l) for l in open(Q + '/ledger.jsonl')]
        except FileNotFoundError: rows = []
        print(f"{'job':<24}{'start':<18}{'wall':>9}{'cpu':>10}{'thr':>5}{'use':>6}{'peak GB':>9}{'exit':>6}")
        for r in rows:
            if len(a) > 1 and r.get('kind') != a[1]: continue
            print(f"{r['name']:<24}{r['start']:<18}{hms(r['wall_s']):>9}{hms(r['cpu_s']):>10}{r['threads']:>5}{r['eff'] * 100:>5.0f}%{r['peak_gb']:>9.1f}{r['code']:>6} {r.get('note') or ''}")
    elif a[0] == 'status':
        with Lock(): jobs = load()
        run = [j for j in jobs if j['state'] == 'running']; wait = sorted((j for j in jobs if j['state'] == 'queued'), key=lambda x: (-x['value'], x['id']))
        fc = free_cores(jobs); decl = budget_used(jobs); shs = shared_held(jobs)
        try: up = alive(int(open(Q + '/daemon.lock').read() or 0))
        except (OSError, ValueError): up = False
        down = '' if up else 'DAEMON DOWN, nothing starts: run `python3 runs/q.py start` | '
        print(f"{down}{alarm_text(jobs)}{time.strftime('%Y-%m-%d %H:%M')} | cores {NCORES - len(fc)}/{NCORES} given out | memory {decl:.0f}/{BUDGET:.0f} GB declared{' (shared ' + ', '.join(f'{k} {v:.0f}' for k, v in shs.items()) + ' GB counted once)' if shs else ''}, {mem_avail_gb():.1f} GB available | GPU {gpu_free()} MiB free | disk / {sys_free_gb():.0f}{' (LOW)' if sys_free_gb() < SYS_RESERVE else ''}, data {disk_free_gb():.0f} GB free | daemon {'up' if up else 'DOWN'}")
        sz, age = scratch_sizes(); big = [(k, v) for k, v in sz if v > SCRATCH_WARN]
        if big: print('SCRATCH on /: ' + ', '.join(f"{k} holds {v:.0f} GB" + (f" ({SCRATCH_OWNER[k]})" if k in SCRATCH_OWNER else '') for k, v in big) + f" (over {SCRATCH_WARN:.0f} GB each; measured {age / 60:.0f} min ago): delete closed runs' files")
        elif sys_free_gb() < 2 * SYS_RESERVE: print(f"SCRATCH on /: {scratch_text()}")
        print('RUNNING' if run else 'RUNNING: nothing')
        for j in run:
            tag = ' [fast lane]' if j.get('short') else ' [BENCHMARK WINDOW: the other jobs are frozen]' if j.get('quiet') else ' [low: idle second threads ' + ','.join(map(str, j['cpus'])) + ']' if j.get('low') else ' [memory bound: one thread per core]' if j.get('membound') else ''
            if j.get('gpu') or j.get('gpu_real'): tag += f" [GPU: declared {j.get('gpu', 0)}, holds {gpu_held(j)} MiB]"
            if j.get('yields'): tag += ' [yields to the GPU]'
            if j.get('filler'): tag += f" [filler, PAUSED {hms(now() - j['paused'])}: cores {j.get('pcores')} went to others]" if j.get('paused') else ' [filler]'
            if j.get('shared'): tag += f" [shares {j['shared'][0]}: {j['shared'][1]:.0f} GB{', NOT PROVEN: counted in full' if j.get('share_bad') else ''}]"
            if j.get('lent'): tag += ' [lends cores ' + ','.join(map(str, j['lent']['cores'])) + ']'
            if j.get('parked'): tag += ' [gave its core to a claim: shares the cores of job ' + str(j['parked']) + ']'
            if j.get('host'): tag += f" [shares the core of job {j['host']}, nice 10]"
            if j.get('idle_cpus'): tag += f" [on idle second threads {j['idle_cpus']}]"
            if j.get('reserve') and j['state'] == 'queued': tag += ' [reserved start window]'
            if j.get('shared_by'): tag += f" [hosts card filler {j['shared_by']}, at nice 19]"
            elif not j.get('short') and not j.get('low') and not j.get('quiet') and not j.get('paused') and len(j['corelist']) + (len(j['lent']['cores']) if j.get('lent') else 0) < j['cores']: tag += f" [{len(j['corelist'])} of its {j['cores']} cores: the others went to a claim]"
            print(f"  {j['name']:<22}{tag} cores {','.join(map(str, sorted(j['corelist'])))} ({len(j['cpus'])} thr) | up {hms(now() - j['started'])} | cpu {hms(j.get('cpu', 0))}, now {j.get('util', 0) * 100:.0f}% of its threads | mem {j.get('mem', 0):.1f} now, {j.get('peak', 0):.1f} peak{f" (real {j['rmem']:.1f} now, {j.get('rpeak', 0):.1f} peak)" if 'rmem' in j else ''}, {j['ram']:.0f} GB cap | value {j['value']:.0f}")
            l = last_line(j['err']) or last_line(j['out'])
            if l: print(f"      {l}")
        print('QUEUED' if wait else 'QUEUED: nothing')
        for j in wait: print(f"  {j['name']:<22}{' [fast lane]' if j.get('short') else ' [benchmark]' if j.get('quiet') else ' [filler]' if j.get('filler') else ''} {j['cores']} cores, {j['ram']:.0f} GB, gpu {j['gpu']} | value {j['value']:.0f} | waits: {j.get('wait') or why_not(j, jobs) or 'next tick'}")
        done = [j for j in jobs if j['state'] in ('done', 'failed')][-(20 if '-v' in a else 5):]
        if done: print('ENDED')
        for j in done: print(f"  {j['name']:<22} {j['state']:<6} wall {hms(j.get('wall', 0))} | cpu {hms(j.get('cpu', 0))} ({j.get('cpu', 0) / max(j.get('wall', 1) * max(len(j['cpus']), 1), 1e-9) * 100:.0f}% of its threads) | peak {j.get('peak', 0):.1f} GB {j.get('note', '')}")
        if fc and not wait: print(f"IDLE: {len(fc)} cores ({','.join(map(str, sorted(fc)))}) have no job and nothing is queued")
        if gpu_free() > 6000: print('IDLE: the GPU has no job')
    else: sys.exit(__doc__)


if __name__ == '__main__': main()
