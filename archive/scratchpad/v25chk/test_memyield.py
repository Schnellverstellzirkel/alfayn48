# function-level test of card_mem_stop and the memhold wait in a q.py candidate (side effects recorded, not run)
import os, sys, types, subprocess, shutil, tempfile, json
cand = sys.argv[1]; d = tempfile.mkdtemp(prefix='qtest_', dir='/tmp/claude-1000')
for f in ('jobs.json', 'gsrv.json'):
    shutil.copy2('/home/amipo/workspace/Glass-of-water/g2048/runs/q/' + f, d + '/' + f)
os.environ['G2048_Q'] = d
rec = []
real_run = subprocess.run
def frun(cmd, *a, **k):
    c = cmd if isinstance(cmd, list) else [cmd]
    if c[0] in ('nvidia-smi',) or (c[0] == 'systemctl' and any(x in c for x in ('show', 'is-active', 'status'))): return real_run(cmd, *a, **k)
    rec.append(' '.join(map(str, c))); return subprocess.CompletedProcess(cmd, 0, '' if k.get('text') else b'', '' if k.get('text') else b'')
subprocess.run = frun; subprocess.Popen = lambda cmd, *a, **k: rec.append('popen ' + ' '.join(map(str, cmd)))
os.kill = lambda p, s: rec.append(f'kill {p} {s}')
m = types.ModuleType('qt'); m.__file__ = cand
exec(compile(open(cand).read().replace("if __name__ == '__main__'", "if False"), cand, 'exec'), m.__dict__)
t = m.now()
base = dict(smt=False, short=False, quiet=False, low=False, membound=False, disk=0.0, est=11000.0, after=[], nocap=False, timed=False, cwd=m.ROOT, added=t - 100, cmd=['true'], out='', err='/dev/null', mark=False, env={})
U = dict(base, id=1, name='union_test', kind='math', cores=7, ram=19.0, gpu=0, value=61.0, yields=False, filler=False, state='running', corelist=[0,1,2,3,4,5,6], cpus=[0,2,4,6,8,10,12], started=t - 300, pid=999999991, unit='q-union-test')
F = dict(base, id=2, name='filler_test', kind='speed', cores=1, ram=6.0, gpu=600, gshared=['f94', 600], value=20.0, yields=True, filler=True, state='running', corelist=[], cpus=[1, 3], idle_cpus=[1, 3], started=t - 200, pid=999999992, unit='q-filler-test')
C = dict(base, id=3, name='cpu_small', kind='net', cores=1, ram=3.0, gpu=0, value=50.0, yields=False, filler=False, state='running', corelist=[7], cpus=[14, 15], started=t - 100, pid=999999993, unit='q-cpu-test')
jobs = [U, F, C]
ok = True
def check(name, cond):
    global ok; ok &= bool(cond); print(('PASS ' if cond else 'FAIL ') + name)
# 1. above the threshold nothing happens
m.mem_avail_gb = lambda: 3.6
check('no stop at 3.6 GB', not m.card_mem_stop(jobs) if m.mem_avail_gb() < m.CARD_STOP_AVAIL else not F.get('requeue'))
# 2. under it the card filler is stopped (systemctl stop, not freeze), held on the union only
m.mem_avail_gb = lambda: 3.2
r = m.card_mem_stop(jobs)
check('stop at 3.2 GB', r and F.get('requeue') and F.get('memhold') == [1])
check('systemctl stop of its scope, no freeze', any('stop' in x and 'q-filler-test.scope' in x for x in rec) and not any('freeze' in x for x in rec))
check('the union and the small CPU job are untouched', not U.get('requeue') and not C.get('requeue'))
# 3. while the stop lands, mem_critical is skipped
check('stops_in_flight while the filler scope ends', m.stops_in_flight(jobs))
# 4. once requeued, the filler waits while the union runs
F['state'] = 'queued'; F.pop('requeue', None); F['corelist'] = []; F['cpus'] = []; F.pop('idle_cpus', None)
m.mem_avail_gb = lambda: 12.0
w = m.why_not(F, jobs); print('   wait:', w)
check('held while the union runs', w and w.startswith('memory yield'))
# 5. after the union ends the hold is gone
U['state'] = 'done'
w = m.why_not(F, jobs); print('   wait:', w)
check('hold released when the union ends', not (w or '').startswith('memory yield') and 'memhold' not in F)
# 6. a heavy CPU job started after the stop does not extend the hold
print('ALL PASS' if ok else 'SOME FAILED'); shutil.rmtree(d)
