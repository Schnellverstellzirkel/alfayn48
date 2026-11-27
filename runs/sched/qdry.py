#!/usr/bin/env python3
"""runs/sched/qdry.py (scheduling agent, 2026-11-24, the coordinator's order after three live-edit faults): test a q.py
change before it replaces the live file.

  python3 runs/sched/qdry.py CANDIDATE.py [LIVE.py]     (LIVE defaults to runs/q.py)

Both planners run ONE plan of their own daemon loop, each on its own copy of the live state directory (jobs.json, gsrv.json,
frozen.json, ledger, util log, ...) taken at the same moment. Nothing acts on the machine: every command that would change
something (systemd-run, systemctl stop/freeze/thaw/kill, taskset, gpuw_server.sh start/stop, signals, cpu affinity) is
recorded instead of run. Read-only probes (nvidia-smi, systemctl show/is-active, gpuw_server.sh status/path, /proc, cgroup
files) are real. Then the two plans are compared: which jobs start, stop, requeue, freeze, and every queued job's wait
reason (numbers masked for the structural diff, shown raw next to it).

Exit 0 when the plans match, 1 when they differ (read the diff: it may be the intended change), 2 when a plan failed
(a traceback in the plan), 3 when the candidate does not compile.
"""
import json, os, re, shutil, subprocess, sys, tempfile, time, types, py_compile
ROOT = '/home/amipo/workspace/Glass-of-water/g2048'; QLIVE = ROOT + '/runs/q'
COPY = ['jobs.json', 'gsrv.json', 'frozen.json', 'ledger.jsonl', 'util.jsonl', 'quiet_last', 'd8seed', 'daemon.caps']

class _Stop(BaseException): pass

def snapshot():
    d = tempfile.mkdtemp(prefix='qdry_', dir='/tmp/claude-1000') if os.path.isdir('/tmp/claude-1000') else tempfile.mkdtemp(prefix='qdry_')
    for f in COPY:
        if os.path.exists(f'{QLIVE}/{f}'): shutil.copy2(f'{QLIVE}/{f}', f'{d}/{f}')
    os.makedirs(d + '/done', exist_ok=True)
    # probes: two tiny jobs that test the start path even when nothing real can start now (a fast-lane job starts whenever
    # fewer than SHORT_MAX short jobs run; a normal one starts when a core is free). Missing starts of probes in the
    # candidate are the fault of 2026-11-24 01:14 (no job started for 8 minutes).
    J = json.load(open(d + '/jobs.json')); i = max([x['id'] for x in J], default=0); t = time.time()
    for k, short in (('qdryshort', True), ('qdrynormal', False)):
        i += 1
        J.append(dict(id=i, name=f'{k}_probe', kind='tst', cores=1, smt=True, short=short, quiet=False, low=False, membound=False, ram=0.1, gpu=0,
                      disk=0.0, value=99.0 if not short else 50.0, est=10.0, after=[], nocap=False, timed=False, yields=False, filler=False, cwd=ROOT,
                      added=t - 1, state='queued', corelist=[], cpus=[], cmd=['true'], out='', err='/dev/null', mark=False, env={}))
    json.dump(J, open(d + '/jobs.json', 'w'))
    return d

def run_child(path, qdir, out):
    """child: load PATH as a module with Q=qdir, patch every side effect, run one daemon plan, write a report to OUT"""
    os.environ['G2048_Q'] = qdir
    rec = []
    real_run, real_popen = subprocess.run, subprocess.Popen
    RO = ('nvidia-smi',)
    def ro(cmd):
        c = cmd if isinstance(cmd, list) else [cmd]
        s = ' '.join(map(str, c))
        if os.path.basename(str(c[0])) in RO: return True
        if c[0] == 'systemctl' and any(x in c for x in ('show', 'is-active', 'status')): return True
        if str(c[0]).endswith('gpuw_server.sh') and len(c) > 1 and c[1] in ('status', 'path'): return True
        if c[0] in ('du', 'df', 'stat', 'cat', 'pgrep', 'ps'): return True
        return False
    class FakeP:
        n = 0
        def __init__(self, cmd):
            FakeP.n += 1; self.pid = 990000000 + FakeP.n; self.args = cmd; self.returncode = None
        def poll(self): return None
        def wait(self, timeout=None): return 0
        def communicate(self, *a, **k): return ('', '')
    def frun(cmd, *a, **k):
        if ro(cmd): return real_run(cmd, *a, **k)
        rec.append(('run', ' '.join(map(str, cmd)) if isinstance(cmd, list) else str(cmd)))
        return subprocess.CompletedProcess(cmd, 0, '' if k.get('text') else b'', '' if k.get('text') else b'')
    def fpopen(cmd, *a, **k):
        if ro(cmd): return real_popen(cmd, *a, **k)
        rec.append(('popen', ' '.join(map(str, cmd)) if isinstance(cmd, list) else str(cmd))); return FakeP(cmd)
    subprocess.run = frun; subprocess.Popen = fpopen
    os.kill = lambda pid, sig: rec.append(('kill', f'{pid} {sig}'))
    os.killpg = lambda pid, sig: rec.append(('killpg', f'{pid} {sig}'))
    os.sched_setaffinity = lambda pid, cpus: rec.append(('affinity', f'{pid} {sorted(cpus)}'))
    os.execv = lambda *a: (_ for _ in ()).throw(_Stop())
    src = open(path).read().replace("if __name__ == '__main__'", "if False")
    m = types.ModuleType('qdry_plan'); m.__file__ = path
    import select as _sel
    calls = {'n': 0}
    def fsel(*a, **k):
        raise _Stop()
    log = []
    class Cap:
        def write(self, s): log.append(s)
        def flush(self): pass
    so, se = sys.stdout, sys.stderr
    try:
        exec(compile(src, path, 'exec'), m.__dict__)
        m.select = types.SimpleNamespace(select=fsel)
        m.SafeOut = lambda f: Cap()
        try: m.daemon()
        except _Stop: pass
        except SystemExit as e: log.append(f'SystemExit {e}\n')
    finally:
        sys.stdout, sys.stderr = so, se
    jobs = json.load(open(qdir + '/jobs.json'))
    st = {j['name']: dict(state=j['state'], wait=j.get('wait'), cores=j.get('corelist'), requeue=bool(j.get('requeue')), paused=bool(j.get('paused')))
          for j in jobs if j['state'] in ('queued', 'running')}
    json.dump(dict(log=''.join(log), rec=rec, jobs=st), open(out, 'w'))

def mask(s): return re.sub(r'\d+(\.\d+)?', '#', s or '')

def main():
    a = sys.argv[1:]
    if not a: sys.exit(__doc__)
    if a[0] == '--child': run_child(a[1], a[2], a[3]); return
    cand = os.path.abspath(a[0]); live = os.path.abspath(a[1] if len(a) > 1 else ROOT + '/runs/q.py')
    try: py_compile.compile(cand, doraise=True)
    except py_compile.PyCompileError as e: print('CANDIDATE DOES NOT COMPILE:', e); sys.exit(3)
    base = snapshot(); dl, dc = base + '_live', base + '_cand'
    shutil.copytree(base, dl); shutil.copytree(base, dc)
    R = {}
    for tag, path, d in (('live', live, dl), ('cand', cand, dc)):
        o = d + '/report.json'; t0 = time.time()
        r = subprocess.run([sys.executable, os.path.abspath(__file__), '--child', path, d, o], capture_output=True, text=True, timeout=300, cwd=ROOT)
        if not os.path.exists(o): print(f'{tag}: the dry plan did not finish (exit {r.returncode})\n{r.stderr[-2000:]}'); sys.exit(2)
        R[tag] = json.load(open(o)); R[tag]['s'] = time.time() - t0
    fail = {t: 'a plan failed' in R[t]['log'] for t in R}
    for t in R:
        print(f"== {t}: plan in {R[t]['s']:.1f} s, {len(R[t]['rec'])} actions recorded{', A PLAN FAILED' if fail[t] else ''}")
    def acts(r):
        out = []
        for l in r['log'].splitlines():
            m2 = re.match(r'^\d\d-\d\d \d\d:\d\d:\d\d (.*)$', l)
            if m2 and not m2.group(1).startswith('daemon '): out.append(m2.group(1))
        return out
    al, ac = acts(R['live']), acts(R['cand'])
    diff = False
    print('-- actions (start, stop, requeue, freeze, ...):')
    for x in sorted(set(map(mask, al)) | set(map(mask, ac))):
        nl, nc = sum(mask(y) == x for y in al), sum(mask(y) == x for y in ac)
        if nl != nc: diff = True; print(f"  {'live' if nl > nc else 'cand'} only: {next(y for y in (al if nl > nc else ac) if mask(y) == x)[:220]}")
    if not diff: print(f'  same ({len(al)} lines)')
    print('-- job states and waits:')
    jl, jc = R['live']['jobs'], R['cand']['jobs']; nd = 0
    for n in sorted(set(jl) | set(jc)):
        x, y = jl.get(n, {}), jc.get(n, {})
        if (x.get('state'), mask(x.get('wait')), x.get('requeue')) != (y.get('state'), mask(y.get('wait')), y.get('requeue')):
            nd += 1; diff = True
            print(f"  {n}:\n     live {x.get('state')} {'requeue ' if x.get('requeue') else ''}| {(x.get('wait') or '-')[:200]}\n     cand {y.get('state')} {'requeue ' if y.get('requeue') else ''}| {(y.get('wait') or '-')[:200]}")
    if not nd: print(f'  same ({len(jl)} jobs)')
    for t in R:
        if fail[t]: print(f'-- {t} traceback:\n' + R[t]['log'][R[t]['log'].find('a plan failed'):][:3000])
    shutil.rmtree(base, ignore_errors=True)
    print(f'(copies kept: {dl} {dc})')
    sys.exit(2 if fail['cand'] else 1 if diff else 0)

if __name__ == '__main__': main()
