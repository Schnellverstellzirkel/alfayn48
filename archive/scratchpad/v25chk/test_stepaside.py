import os, sys, types, subprocess, shutil, tempfile
cand = sys.argv[1]; d = tempfile.mkdtemp(prefix='qtest_', dir='/tmp/claude-1000')
for f in ('jobs.json', 'gsrv.json'): shutil.copy2('/home/amipo/workspace/Glass-of-water/g2048/runs/q/' + f, d + '/' + f)
os.environ['G2048_Q'] = d; rec = []; real_run = subprocess.run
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
U = dict(base, id=1, name='union_test', kind='math', cores=7, ram=19.0, gpu=0, value=61.0, yields=False, filler=False, state='running', corelist=[0,1,2,3,4,5,6], cpus=[0,2,4,6,8,10,12], started=t - 1300, pid=999999991, unit='q-union-test', rmem=9.0, rpeak=9.0, rpeak_t=t - 900, fullroom=True, early=12.5)
F1 = dict(base, id=2, name='filler_run', kind='speed', cores=1, ram=6.0, gpu=600, gshared=['f94', 5800], value=20.0, yields=True, filler=True, state='running', corelist=[], cpus=[1, 3], idle_cpus=[1, 3], started=t - 200, pid=999999992, unit='q-filler-run', rmem=2.0)
F2 = dict(base, id=3, name='filler_q', kind='speed', cores=1, ram=6.0, gpu=600, gshared=['f94', 5800], value=20.0, yields=True, filler=True, state='queued', corelist=[], cpus=[])
C = dict(base, id=4, name='cpu_q', kind='net', cores=1, ram=3.0, gpu=0, value=50.0, yields=False, filler=False, state='queued', corelist=[], cpus=[])
jobs = [U, F1, F2, C]; ok = True
def check(n, c):
    global ok; ok &= bool(c); print(('PASS ' if c else 'FAIL ') + n)
m.mem_avail_gb = lambda: 13.0
rf = m.room_total(jobs, m.growth_room, [F2]); rc = m.room_total(jobs, m.growth_room, [C])
print(f'   union room counted for a card filler {rf:.1f} GB, for a CPU job {rc:.1f} GB')
check('card filler counts the union up to early 12.5 (room 3.5)', abs(rf - 3.5) < 0.6)
check('CPU job counts the union up to 19 (room 10)', abs(rc - 10.0) < 0.6)
U.pop('early'); U['stepaside'] = True
m.stepaside(jobs)
check('running card filler stopped by step aside', F1.get('requeue') and F1.get('memhold') == [1] and any('q-filler-run.scope' in x and 'stop' in x for x in rec))
check('queued card filler held', F2.get('memhold') == [1])
check('step aside done once', 'stepaside' not in U)
w = m.why_not(F2, jobs); print('   wait:', w); check('held while the union runs', (w or '').startswith('memory yield'))
rf2 = m.room_total(jobs, m.growth_room, [F2]); check('without early the filler counts it up to 19', abs(rf2 - 10.0) < 0.6)
print('ALL PASS' if ok else 'SOME FAILED'); shutil.rmtree(d)
