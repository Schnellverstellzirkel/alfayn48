#!/usr/bin/env python3
"""runs/q.py: the job planner of this machine (8 cores with 2 threads each, 30 GB of memory, one 8 GB GPU).

Every job declares what it needs: cores, memory, GPU memory, and a value. The daemon starts a job only when all of it
is free, highest value first. A started job is pinned to its own cores (taskset), gets as many worker threads as it has
CPUs (RAYON_NUM_THREADS), runs at nice 10, and sits in its own cgroup with a memory cap (systemd-run --user --scope,
no root needed), so a job that outgrows its declaration dies alone. When a job ends, its measured cost (wall time,
CPU time, peak memory, CPU use of its threads) goes to runs/q/ledger.jsonl, and the next plan uses measured numbers.

  q.py add NAME --cores C [--membound | --low] --ram GB [--gpu MIB] [--disk GB] [--value V] [--after NAME]... [--out F] [--err F]
                [--env K=V]... [--kind K] [--nocap] [--mark] -- COMMAND ARGS...
  q.py adopt NAME --pid PID --cores C [--smt] --ram GB [--gpu MIB]     a job started outside: pin it, count it
  q.py status [-v]            what runs (with its CPU use and last output line), what waits and why, what is idle
  q.py cancel NAME            drop a queued job, or stop a running one (its whole cgroup)
  q.py set NAME [--ram GB] [--value V]   change the declared memory or the value of a queued or running job. For a
                              running job only the accounting changes (for example a trainer whose side evaluation
                              skips its turn by itself when memory is short), its cap stays.
  q.py ledger [KIND]          measured costs of finished jobs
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

Cores: a job gets whole cores, and both threads of each (since 2026-11-18 12:40; --smt is still accepted and means the
same). A job that is bound by memory latency (the search of the big network: it gains nothing from the second thread,
journal 2026-11-11) says --membound and runs one thread per core (CPU 2k of core k). The second threads of its cores
are idle and are lent: a short job takes them first, and a job added with --low runs on them only (it holds no core,
waits until enough of them are idle, has no time limit and the lowest priority; --cores is then a count of threads).
Memory: the declared GB of all running jobs must stay within BUDGET, and the kernel must report the job's GB plus
RESERVE as available at the start. The cap counts the job's page cache too; the kernel reclaims that first.
"""
import sys, os, json, time, fcntl, subprocess, signal, shlex, select

ROOT = '/home/amipo/workspace/Glass-of-water/g2048'
Q = os.environ.get('G2048_Q', ROOT + '/runs/q')   # G2048_Q: another state directory, for tests of the planner itself
NCORES, BUDGET, RESERVE, GPU_MARGIN, TICK = 8, 28.0, 3.0, 300, 5   # 28 since 2026-11-13: the trainer declares 10 GB and uses 7; the RESERVE test on real memory is the guard
DISK, DISK_RESERVE = '/mnt/steamlibrary', 10.0
SYS_DISK, SYS_RESERVE = '/', float(os.environ.get('G2048_Q_SYSRESERVE', 30))      # no job starts with less free space on the system disk
SCRATCH = os.environ.get('G2048_Q_SCRATCH', '/tmp/claude-1000/*/*/scratchpad')     # the scratch folders of the agents (on the system disk)
SCRATCH_WARN, SCRATCH_EVERY = float(os.environ.get('G2048_Q_SCRATCHWARN', 40)), 300.0
SCRATCH_OWNER = {'td': 'networks agent', 'speed': 'speed agent'}
FLOOR = {k: int(v) for k, v in (x.split('=') for x in os.environ.get('G2048_Q_FLOOR', 'net=6,tech=1,speed=1').split(','))}   # cores a role can always take back
CLAIM_AFTER = float(os.environ.get('G2048_Q_CLAIM', 30))        # a job under its role's floor takes cores back after this wait (a GPU job at once)
LOAN_AFTER = float(os.environ.get('G2048_Q_LOAN', 300))         # a job whose role holds no core borrows cores after this wait
AGE = float(os.environ.get('G2048_Q_AGE', 120))                 # a job that waited this long for cores goes first
SHORT_LIMIT, SHORT_MAX, SHORT_CORES = float(os.environ.get('G2048_Q_SHORT', 45)), 2, 2
QUIET_LIMIT, QUIET_EVERY = float(os.environ.get('G2048_Q_QUIET', 120)), float(os.environ.get('G2048_Q_EVERY', 1200))
os.makedirs(Q + '/done', exist_ok=True)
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
def gpu_plan_free(jobs):
    """MiB of the GPU a new job can count on: what the card reports free, less what the running jobs declared (or were
    seen to hold) and have not taken yet"""
    free, _ = gpu_now(); promised = 0
    for x in jobs:
        if x['state'] == 'running' and (x.get('gpu') or x.get('gpu_real')): promised += max(max(x.get('gpu', 0), x.get('gpu_real', 0)) - gpu_held(x), 0)
    return free - promised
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
def share_check(jobs):
    """the daemon, every plan: a job that declared --shared must map the shared copy within SHARE_GRACE seconds"""
    for x in jobs:
        if x['state'] != 'running' or not x.get('shared') or x.get('share_ok') or x.get('share_bad'): continue
        if rss_file_gb(x) >= 1.0: x['share_ok'] = True; continue
        if now() - x.get('started', now()) > SHARE_GRACE:
            x['share_bad'] = True
            print(f"{time.strftime('%m-%d %H:%M:%S')} WARNING: {x['name']} declared --shared {x['shared'][0]}:{x['shared'][1]:.0f} but maps no shared network after {SHARE_GRACE:.0f} s (a program built before runs/speed_apply_sharednet.py, or G2048_NETSHARE=0): its full {x['ram']:.0f} GB are counted from now on", flush=True)
def budget_used(jobs, extra=None):
    """GB of the memory budget taken by the running jobs (and job `extra`, or a list of jobs): a KEY of --shared counts once"""
    tot, sh = 0.0, {}
    ex = extra if isinstance(extra, list) else [extra] if extra else []
    for x in [x for x in jobs if x['state'] == 'running' and not x.get('requeue')] + ex:
        k = share_of(x)
        if k: tot += x['ram'] - k[1]; sh[k[0]] = max(sh.get(k[0], 0.0), k[1])
        else: tot += x['ram']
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
def gpu_reserve(j, jobs):
    """GB of the memory budget that a yielding job leaves for the GPU job of another role"""
    other = [x for x in jobs if x.get('gpu', 0) >= 1000 and x.get('kind') != j.get('kind')]
    if any(x['state'] == 'running' for x in other): return 0.0   # the card is taken: its job is in the budget already
    q = [x['ram'] for x in other if x['state'] == 'queued']
    if q: return max(q)
    r = [x for x in other if x['state'] in ('done', 'failed') and now() - x.get('ended', 0) < GPU_RECENT]
    return max(r, key=lambda x: x.get('ended', 0))['ram'] if r else 0.0
def make_room(j, jobs):
    """a queued GPU job j has room on the card and waits for memory: stop yielding jobs, newest first, until the budget fits"""
    vict = sorted((x for x in jobs if x['state'] == 'running' and x.get('yields') and not x.get('requeue') and not x.get('external') and x.get('unit')), key=lambda x: -x.get('started', 0))
    take = []
    for x in vict:
        if budget_used(jobs, j) <= BUDGET and mem_avail_gb() + sum(v.get('mem', v['ram']) for v in take) >= j['ram'] + RESERVE: break
        take.append(x); x['requeue'] = True
    if not take or budget_used(jobs, j) > BUDGET:
        for x in take: x.pop('requeue', None)
        return False
    for x in take:
        subprocess.run(['systemctl', '--user', 'stop', '--no-block', x['unit'] + '.scope'], capture_output=True, timeout=30)
        print(f"{time.strftime('%m-%d %H:%M:%S')} yield: {x['name']} is stopped and goes back to the queue: {j['name']} (GPU) waited for memory", flush=True)
    return True
def gpu_why(j, jobs):
    free, _ = gpu_now(); plan = gpu_plan_free(jobs)
    return f"GPU: {free} MiB free" + (f", {free - plan} of them promised to running jobs that have not taken them yet" if plan < free else '') + f", needs {j['gpu']} + {GPU_MARGIN}"
def gpu_check(jobs):
    """the daemon, every plan: what every running job holds on the GPU against what it declared"""
    _, procs = gpu_now()
    if not procs: return
    for x in jobs:
        if x['state'] != 'running': continue
        held = gpu_held(x)
        if held > x.get('gpu_real', 0):
            x['gpu_real'] = held
            if held > 1.1 * x.get('gpu', 0) + 50 and held > x.get('gpu_warned', 0) * 1.1:
                x['gpu_warned'] = held
                print(f"{time.strftime('%m-%d %H:%M:%S')} WARNING: {x['name']} declared {x.get('gpu', 0)} MiB of the GPU and holds {held} MiB: counted with {held} from now on; declare it with --gpu MIB", flush=True)
def alive(pid):
    try:
        return open(f'/proc/{pid}/stat').read().rsplit(')', 1)[1].split()[0] != 'Z'
    except OSError: return False
def cpus_of(cores, smt): return sorted(c for k in cores for c in ([2 * k, 2 * k + 1] if smt else [2 * k]))
def idle_seconds(jobs):
    """the second threads (CPU 2k + 1) of the cores of running memory-bound jobs that no short or low job uses"""
    taken = {c for x in jobs if x['state'] == 'running' and (x.get('short') or x.get('low')) for c in x.get('cpus', [])}
    return sorted(2 * k + 1 for x in jobs if x['state'] == 'running' and not x.get('short') and not x.get('low') and not x.get('quiet') and not x['smt'] for k in x['corelist'] if 2 * k + 1 not in taken)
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
def cg_read(job):
    """current numbers of the job's cgroup: (cpu seconds, memory now GB, memory peak GB, kills at the cap), or None"""
    cg = job.get('cgroup')
    if not cg: return None
    try:
        cpu = next(int(l.split()[1]) for l in open(cg + '/cpu.stat') if l.startswith('usage_usec')) / 1e6
        cur = int(open(cg + '/memory.current').read()) / 2**30; peak = int(open(cg + '/memory.peak').read()) / 2**30
        oom = next((int(l.split()[1]) for l in open(cg + '/memory.events') if l.startswith('oom_kill')), 0)
        return cpu, cur, peak, oom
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
    units = [x['unit'] + '.scope' for x in jobs if x['state'] == 'running' and x.get('unit') and not x.get('external')]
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
    need = j['cores'] - len(free_cores(jobs))
    if need <= 0: return True
    held = held_cores(jobs); k = j.get('kind')
    usable = [x for x in jobs if x['state'] == 'running' and x['corelist'] and not (x.get('short') or x.get('quiet') or x.get('low') or x.get('gpu') or x.get('timed') or x.get('external') or x.get('parked'))]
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
    if need > 0: return False
    why = 'the GPU is free for it' if j['gpu'] else f"its role {k} is under its floor of {FLOOR.get(k, 0)} cores"
    changed = [x for x in usable if left[x['id']] < len(x['corelist'])]
    for x in changed:   # the jobs that keep cores first: the parked ones follow them
        if left[x['id']] == 0: continue
        give = sorted(x['corelist'])[left[x['id']]:]; x['corelist'] = sorted(x['corelist'])[:left[x['id']]]; x['cpus'] = cpus_of(x['corelist'], x['smt'])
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
                x['corelist'] = [fc[0]]; x['cpus'] = cpus_of(x['corelist'], x['smt']); del x['parked']
                print(f"{time.strftime('%m-%d %H:%M:%S')} claim ends: {x['name']} has core {x['corelist']} of its own again", flush=True); repin(x); continue
            hs = [y for y in run.values() if y is not x and y.get('kind') == x.get('kind') and y['corelist']]
            if not hs: continue
            h = max(hs, key=lambda y: len(y['corelist'])); x['parked'] = h['id']
        cp = cpus_of(h['corelist'], x['smt'])
        if cp != x['cpus']: x['cpus'] = cp; repin(x)


def regrow(jobs):
    """free cores go back to the running jobs that hold fewer than they declared (they gave cores to a claim), parked jobs
    first. Only when no queued job waits for cores."""
    if any(x['state'] == 'queued' and (x.get('wait') or '').startswith('cores') for x in jobs): return
    for x in sorted((x for x in jobs if x['state'] == 'running' and not (x.get('short') or x.get('quiet') or x.get('low') or x.get('external'))), key=lambda x: (not x.get('parked'), -x['value'], x['started'])):
        want = x['cores'] - len(x['corelist']) - (len(x['lent']['cores']) if x.get('lent') else 0); fc = free_cores(jobs)
        if want <= 0 or not fc: continue
        got = fc[:want]; x['corelist'] = sorted(x['corelist'] + got); x['cpus'] = cpus_of(x['corelist'], x['smt']); x.pop('parked', None)
        print(f"{time.strftime('%m-%d %H:%M:%S')} claim ends: {x['name']} has cores {got} back and holds {x['corelist']}", flush=True); repin(x)


def lend(j, jobs, held):
    """cores for the queued job j, which has none to start on: taken from the running jobs of the role that holds the most
    (the youngest job first). True when enough cores are free afterwards."""
    need = j['cores'] - len(free_cores(jobs))
    if need <= 0: return True
    can = lambda x: 0 if (x.get('short') or x.get('quiet') or x.get('gpu') or x.get('timed') or x.get('lent') or x.get('parked') or x.get('kind') == j.get('kind')) else (1 if len(x['corelist']) == 2 else len(x['corelist']) // 3)
    lenders = sorted((x for x in jobs if x['state'] == 'running' and can(x) > 0), key=lambda x: (-held.get(x.get('kind'), 0), -x['started']))
    plan = []
    for x in lenders:
        n = min(need, can(x)); plan.append((x, n)); need -= n
        if need <= 0: break
    if need > 0: return False
    for x, n in plan:
        give = sorted(x['corelist'])[-n:]; x['corelist'] = [c for c in x['corelist'] if c not in give]; x['cpus'] = cpus_of(x['corelist'], x['smt'])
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
                x['corelist'] = sorted(x['corelist'] + l['cores']); x['cpus'] = cpus_of(x['corelist'], x['smt'])
                print(f"{time.strftime('%m-%d %H:%M:%S')} loan ends: {x['name']} has cores {l['cores']} back after {now() - l['since']:.0f} s", flush=True)
                repin(x)


def why_not(j, jobs):
    """None if job j can start now, else the reason it waits"""
    names = {x['name']: x for x in jobs}
    for d in j['after']:
        st = names.get(d, {}).get('state')
        if st != 'done': return f'after {d} ({st})'
    q = quiet_running(jobs)
    if q: return f"benchmark window of {q['name']} (at most {QUIET_LIMIT:.0f} s)"
    if sys_free_gb() < SYS_RESERVE: return f"system disk: {SYS_DISK} has {sys_free_gb():.0f} GB free, no job starts under {SYS_RESERVE:.0f} (largest scratch directories: {scratch_text()}): delete closed runs' files"
    if j.get('low'):
        if mem_why(j, jobs): return mem_why(j, jobs)
        if j['gpu'] and gpu_plan_free(jobs) < j['gpu'] + GPU_MARGIN: return gpu_why(j, jobs)
        if len(idle_seconds(jobs)) < j['cores']: return f"idle second threads: needs {j['cores']}, {len(idle_seconds(jobs))} idle (the cores of memory-bound jobs)"
        return None
    if j.get('quiet') or j.get('short'):
        if j.get('quiet') and now() - quiet_last() < QUIET_EVERY: return f"benchmark windows are {QUIET_EVERY / 60:.0f} minutes apart: the next one opens at {time.strftime('%H:%M:%S', time.localtime(quiet_last() + QUIET_EVERY))}"
        if j.get('short') and sum(1 for x in jobs if x['state'] == 'running' and x.get('short')) >= SHORT_MAX: return f'fast lane: {SHORT_MAX} short jobs run already'
        if mem_why(j, jobs): return mem_why(j, jobs)
        if j['gpu'] and gpu_plan_free(jobs) < j['gpu'] + GPU_MARGIN: return gpu_why(j, jobs)
        return None
    decl = budget_used(jobs); after = budget_used(jobs, j)
    if after > BUDGET: return f"memory budget: {decl:.0f} GB declared by running jobs + {after - decl:.0f} > {BUDGET:.0f}"
    if not j['gpu']:
        names = {x['name']: x for x in jobs}
        for g in (x for x in jobs if x['state'] == 'queued' and x.get('gpu', 0) and x is not j and all(names.get(d, {}).get('state') == 'done' for d in x['after'])):
            if gpu_plan_free(jobs) >= g['gpu'] + GPU_MARGIN and budget_used(jobs, [j, g]) > BUDGET:
                return f"GPU first: {g['name']} is queued with room on the card and needs {budget_used(jobs, g) - decl:.0f} GB of the memory budget"
    if j.get('yields') and not j['gpu']:
        g = gpu_reserve(j, jobs)
        if g and after + g > BUDGET: return f"yields: {g:.0f} GB of the memory budget are kept for the GPU job of another role (queued, or one ended in the last {GPU_RECENT / 60:.0f} minutes)"
    if mem_why(j, jobs): return mem_why(j, jobs)
    if j['gpu'] and gpu_plan_free(jobs) < j['gpu'] + GPU_MARGIN: return gpu_why(j, jobs)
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
        fc = free_cores(jobs); big = max((x for x in jobs if x['state'] == 'running' and not x.get('short') and not x.get('low')), key=lambda x: (not x['smt'], len(x['corelist'])), default=None)
        idle = idle_seconds(jobs); limit = SHORT_LIMIT
        if len(fc) < j['cores'] and idle: j['corelist'] = []; j['_cpus'] = idle[:j['cores'] * (2 if j['smt'] else 1)]   # the idle second threads of memory-bound jobs
        else: j['corelist'] = (fc + (sorted(big['corelist'], reverse=True) if big else []))[:j['cores']]
    elif j.get('low'): j['corelist'] = []; j['_cpus'] = idle_seconds(jobs)[:j['cores']]
    else: j['corelist'] = free_cores(jobs)[:j['cores']]
    cpus = j.pop('_cpus', None) or cpus_of(j['corelist'], j['smt']); j['cpus'] = cpus
    unit = f"g2048q-{j['id']}-{j['name']}"
    env = dict(os.environ, RAYON_NUM_THREADS=str(len(cpus)), OMP_NUM_THREADS=str(len(cpus)), OPENBLAS_NUM_THREADS=str(len(cpus)))
    env.update(j['env'])   # a job may set its own thread count (a duplicate keyword killed the daemon on 2026-11-12)
    inner = 'exec ' + ' '.join(shlex.quote(c) for c in j['cmd']) + (f" >> {shlex.quote(j['out'])}" if j['out'] else '') + f" 2>> {shlex.quote(j['err'])}"
    cmd = ['systemd-run', '--user', '--scope', '--quiet', f'--unit={unit}']   # no --collect: a failed scope stays readable until finish() has asked why
    if not j['nocap']: cmd += ['-p', f"MemoryMax={int(j['ram'] * 1024)}M", '-p', 'MemorySwapMax=0']
    cmd += ['--', 'nice', '-n', '5' if j.get('short') else '19' if j.get('low') else '10', 'taskset', '-c', ','.join(map(str, cpus))]
    if limit: cmd += ['timeout', '-k', '2', f'{limit:.0f}']   # exit code 124 when the limit is reached
    cmd += ['bash', '-c', inner]
    p = subprocess.Popen(cmd, cwd=j['cwd'], env=env, start_new_session=True, stdin=subprocess.DEVNULL, stdout=open(Q + '/daemon.log', 'a'), stderr=subprocess.STDOUT)
    j.update(state='running', pid=p.pid, unit=unit, started=now(), cgroup=None, cpu=0.0, peak=0.0, util=0.0, oom=0, mem=0.0, share_ok=None, share_bad=None)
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
        for k in ('pid', 'unit', 'cgroup', 'code', 'note', 'gpu_real', 'gpu_warned'): j.pop(k, None)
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
    if code == 124 and (j.get('short') or j.get('quiet')): j['note'] = f"killed at the time limit of its lane ({SHORT_LIMIT if j.get('short') else QUIET_LIMIT:.0f} s)"
    if j.get('quiet'): thaw_all()
    rec = {k: j.get(k) for k in ('name', 'kind', 'cores', 'smt', 'ram', 'gpu', 'code', 'note')}
    rec.update(wall_s=round(wall), cpu_s=round(cpu), peak_gb=round(j.get('peak', 0.0), 2), threads=len(j['cpus']),
               eff=round(cpu / max(wall * len(j['cpus']), 1e-9), 2), start=time.strftime('%Y-%m-%d %H:%M', time.localtime(j['started'])), cmd=' '.join(j['cmd'])[:300])
    try:
        with open(Q + '/ledger.jsonl', 'a') as f: f.write(json.dumps(rec) + '\n')
    except OSError as e: print(f"{time.strftime('%m-%d %H:%M:%S')} the ledger line of {j['name']} could not be written ({e})", flush=True)
    mark_done(j, code)
    print(f"{time.strftime('%m-%d %H:%M:%S')} end {j['name']}: exit {code}, wall {hms(wall)}, cpu {hms(cpu)}, peak {j.get('peak', 0):.1f} GB {j.get('note', '')}", flush=True)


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
                    if j.get('t_last') and c >= j.get('cpu', 0.0): j['util'] = (c - j.get('cpu', 0.0)) / max(t - j['t_last'], 1e-9) / len(j['cpus'])
                    j['cpu'] = max(c, j.get('cpu', 0.0)); j['t_last'] = t
                    if s: j['mem'], j['peak'], j['oom'] = s[1], max(s[2], j.get('peak', 0.0)), s[3]
                    cp = procs.get(j['id'])
                    if cp is not None:
                        try: pid, st, ru = os.wait4(cp, os.WNOHANG)
                        except ChildProcessError: pid, st, ru = cp, 0, None
                        if pid: finish(j, os.waitstatus_to_exitcode(st), ru); del procs[j['id']]; give_back(j, jobs)
                    elif not alive(j['pid']): finish(j, j.get('code', 0) or 0, None); give_back(j, jobs)   # adopted, or started by an earlier daemon: exit code unknown
                give_back(None, jobs)   # a borrower that was cancelled or lost: its cores go back too
                gpu_check(jobs)         # what the running jobs hold on the GPU against what they declared
                share_check(jobs)       # a declared share must be a mapping of the shared copy
                sync_parked(jobs)       # a parked job follows its host, or takes a free core when the host has ended
                if os.path.exists(Q + '/frozen.json') and not quiet_running(jobs): thaw_all()   # no window is open: nothing may stay frozen
                first = None   # a job that has waited AGE seconds for cores: no later job takes cores before it
                # fair shares (2026-11-18 00:55): among equal values, the job of the role (kind: tech, net, speed) that holds the
                # fewest cores now goes first, then the oldest. Seen at 00:52: one role held all 8 cores with three jobs while the
                # GPU job of another role and a 1-core job waited, the GPU idle.
                held = held_cores(jobs)
                for j in sorted((x for x in jobs if x['state'] == 'queued'), key=lambda x: (-x['value'], held.get(x.get('kind'), 0), x['id'])):
                    r = why_not(j, jobs); claimed = False
                    if r and r.startswith('memory') and j['gpu'] and not j.get('yields') and gpu_plan_free(jobs) >= j['gpu'] + GPU_MARGIN: make_room(j, jobs)
                    # the floors and the GPU (top of the file): a job that asks for the GPU while the GPU has room takes its cores at
                    # once; a job whose role holds less than its floor takes them after CLAIM_AFTER seconds, up to the floor
                    if r and r.startswith('cores') and not j.get('short') and not j.get('quiet') and not j.get('low'):
                        need = j['cores'] - len(free_cores(jobs)); k = j.get('kind')
                        if (j['gpu'] or (need <= FLOOR.get(k, 0) - held.get(k, 0) and now() - j['added'] > CLAIM_AFTER)) and claim(j, jobs): held = held_cores(jobs); r = why_not(j, jobs); claimed = r is None
                    # a role without any core that has waited long enough borrows cores (see the top of the file)
                    if r and r.startswith('cores') and not j.get('short') and not j.get('quiet') and held.get(j.get('kind'), 0) == 0 and now() - j['added'] > LOAN_AFTER and lend(j, jobs, held): held = held_cores(jobs); r = why_not(j, jobs)
                    # GPU first beats the starvation rule (2026-11-20 03:25): seen at 03:22, a GPU job of 2 cores waited behind a CPU job
                    # of 3 cores that had waited 120 s, with 2 cores free and the GPU idle. A GPU job that fits starts now.
                    if r is None and first and not claimed and not j.get('short') and not j.get('quiet') and not j['gpu']: r = f'{first} has waited more than {AGE:.0f} s for cores and goes first'
                    if r and r.startswith('cores') and not first and now() - j['added'] > AGE: first = j['name']
                    j['wait'] = r
                    if r is None:
                        procs[j['id']] = start(j, jobs).pid; held[j.get('kind')] = held.get(j.get('kind'), 0) + len(j['corelist'])
                        print(f"{time.strftime('%m-%d %H:%M:%S')} start {j['name']}: cores {j['corelist']} cpus {j['cpus']}, {j['ram']:.0f} GB, gpu {j['gpu']} MiB, pid {j['pid']}", flush=True)
                regrow(jobs)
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
                ram=float(o['ram']), gpu=int(o.get('gpu', 0)), disk=float(o.get('disk', 0)), value=float(o.get('value', 50)), after=o.get('after', []), nocap=bool(o.get('nocap')), timed=bool(o.get('timed')), yields=bool(o.get('yield')), shared=shared_opt(o.get('shared'), o['ram']),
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
        o, cmd = parse(a[2:], {'smt', 'membound', 'low', 'nocap', 'mark', 'short', 'quiet', 'timed', 'yield'}, ('after', 'env')); assert cmd, 'no command after --'
        with Lock():
            jobs = load(); j = new_job(jobs, a[1], o)
            j.update(cmd=cmd, out=o.get('out', ''), err=o.get('err', f"{Q}/{j['id']}-{a[1]}.err"), mark=bool(o.get('mark'))); jobs.append(j)
            if not save(jobs): sys.exit('the queue could not be written (is the disk full?): the job is NOT queued')
        wake_daemon()
        print(f"queued {a[1]} (id {j['id']}){' in the fast lane' if j['short'] else ' as a benchmark window' if j['quiet'] else ''}: {j['cores']} cores{' with both threads' if j['smt'] else ''}, {j['ram']:.0f} GB, gpu {j['gpu']} MiB, value {j['value']:.0f}")
    elif a[0] == 'adopt':
        o, _ = parse(a[2:], {'smt', 'membound'}, ('after', 'env')); pid = int(o['pid']); assert alive(pid), 'no such process'
        with Lock():
            jobs = load(); j = new_job(jobs, a[1], o); j['corelist'] = free_cores(jobs)[:j['cores']]; assert len(j['corelist']) == j['cores'], 'not enough free cores'
            j['cpus'] = cpus_of(j['corelist'], j['smt'])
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
            if not save(jobs): sys.exit('the queue could not be written (is the disk full?): nothing changed')
        wake_daemon()
        print(f"{a[1]} ({j['state']}): {j['ram']:.0f} GB declared, value {j['value']:.0f}" + (' (the memory cap of a running job stays as it was set at its start)' if j['state'] == 'running' and 'ram' in o else ''))
    elif a[0] == 'cancel':
        with Lock():
            jobs = load()
            for j in jobs:
                if j['name'] != a[1] or j['state'] not in ('queued', 'running'): continue
                if j['state'] == 'running':
                    if j.get('external'): sys.exit('an adopted job is not mine to stop: stop it by its PID')
                    subprocess.run(['systemctl', '--user', 'stop', j['unit'] + '.scope']); j['code'] = -15; j['note'] = 'cancelled'
                    print(f"stopped {j['name']} (unit {j['unit']}); the daemon records it at its next tick")
                else: j['state'] = 'cancelled'; mark_done(j, 143); print(f"dropped {j['name']} from the queue")
            save(jobs)
        wake_daemon()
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
        print(f"{down}{time.strftime('%Y-%m-%d %H:%M')} | cores {NCORES - len(fc)}/{NCORES} given out | memory {decl:.0f}/{BUDGET:.0f} GB declared{' (shared ' + ', '.join(f'{k} {v:.0f}' for k, v in shs.items()) + ' GB counted once)' if shs else ''}, {mem_avail_gb():.1f} GB available | GPU {gpu_free()} MiB free | disk / {sys_free_gb():.0f}{' (LOW)' if sys_free_gb() < SYS_RESERVE else ''}, data {disk_free_gb():.0f} GB free | daemon {'up' if up else 'DOWN'}")
        sz, age = scratch_sizes(); big = [(k, v) for k, v in sz if v > SCRATCH_WARN]
        if big: print('SCRATCH on /: ' + ', '.join(f"{k} holds {v:.0f} GB" + (f" ({SCRATCH_OWNER[k]})" if k in SCRATCH_OWNER else '') for k, v in big) + f" (over {SCRATCH_WARN:.0f} GB each; measured {age / 60:.0f} min ago): delete closed runs' files")
        elif sys_free_gb() < 2 * SYS_RESERVE: print(f"SCRATCH on /: {scratch_text()}")
        print('RUNNING' if run else 'RUNNING: nothing')
        for j in run:
            tag = ' [fast lane]' if j.get('short') else ' [BENCHMARK WINDOW: the other jobs are frozen]' if j.get('quiet') else ' [low: idle second threads ' + ','.join(map(str, j['cpus'])) + ']' if j.get('low') else ' [memory bound: one thread per core]' if j.get('membound') else ''
            if j.get('gpu') or j.get('gpu_real'): tag += f" [GPU: declared {j.get('gpu', 0)}, holds {gpu_held(j)} MiB]"
            if j.get('yields'): tag += ' [yields to the GPU]'
            if j.get('shared'): tag += f" [shares {j['shared'][0]}: {j['shared'][1]:.0f} GB{', NOT PROVEN: counted in full' if j.get('share_bad') else ''}]"
            if j.get('lent'): tag += ' [lends cores ' + ','.join(map(str, j['lent']['cores'])) + ']'
            if j.get('parked'): tag += ' [gave its core to a claim: shares the cores of job ' + str(j['parked']) + ']'
            elif not j.get('short') and not j.get('low') and not j.get('quiet') and len(j['corelist']) + (len(j['lent']['cores']) if j.get('lent') else 0) < j['cores']: tag += f" [{len(j['corelist'])} of its {j['cores']} cores: the others went to a claim]"
            print(f"  {j['name']:<22}{tag} cores {','.join(map(str, sorted(j['corelist'])))} ({len(j['cpus'])} thr) | up {hms(now() - j['started'])} | cpu {hms(j.get('cpu', 0))}, now {j.get('util', 0) * 100:.0f}% of its threads | mem {j.get('mem', 0):.1f} now, {j.get('peak', 0):.1f} peak, {j['ram']:.0f} GB cap | value {j['value']:.0f}")
            l = last_line(j['err']) or last_line(j['out'])
            if l: print(f"      {l}")
        print('QUEUED' if wait else 'QUEUED: nothing')
        for j in wait: print(f"  {j['name']:<22}{' [fast lane]' if j.get('short') else ' [benchmark]' if j.get('quiet') else ''} {j['cores']} cores, {j['ram']:.0f} GB, gpu {j['gpu']} | value {j['value']:.0f} | waits: {j.get('wait') or why_not(j, jobs) or 'next tick'}")
        done = [j for j in jobs if j['state'] in ('done', 'failed')][-(20 if '-v' in a else 5):]
        if done: print('ENDED')
        for j in done: print(f"  {j['name']:<22} {j['state']:<6} wall {hms(j.get('wall', 0))} | cpu {hms(j.get('cpu', 0))} ({j.get('cpu', 0) / max(j.get('wall', 1) * max(len(j['cpus']), 1), 1e-9) * 100:.0f}% of its threads) | peak {j.get('peak', 0):.1f} GB {j.get('note', '')}")
        if fc and not wait: print(f"IDLE: {len(fc)} cores ({','.join(map(str, sorted(fc)))}) have no job and nothing is queued")
        if gpu_free() > 6000: print('IDLE: the GPU has no job')
    else: sys.exit(__doc__)


if __name__ == '__main__': main()
