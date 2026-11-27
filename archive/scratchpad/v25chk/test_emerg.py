import os, sys, types, subprocess, shutil, tempfile
cand = sys.argv[1]; d = tempfile.mkdtemp(prefix='qtest_', dir='/tmp/claude-1000')
for f in ('jobs.json', 'gsrv.json'): shutil.copy2('/home/amipo/workspace/Glass-of-water/g2048/runs/q/' + f, d + '/' + f)
os.environ['G2048_Q'] = d; rec = []; real_run = subprocess.run
def frun(cmd, *a, **k):
    c = cmd if isinstance(cmd, list) else [cmd]
    if c[0] in ('nvidia-smi',) or (c[0] == 'systemctl' and any(x in c for x in ('show', 'is-active', 'status'))): return real_run(cmd, *a, **k)
    rec.append(' '.join(map(str, c))); return subprocess.CompletedProcess(cmd, 0, '' if k.get('text') else b'', '' if k.get('text') else b'')
subprocess.run = frun; subprocess.Popen = lambda cmd, *a, **k: rec.append('popen')
kills = []; os.kill = lambda p, s: kills.append(p)
m = types.ModuleType('qt'); m.__file__ = cand
exec(compile(open(cand).read().replace("if __name__ == '__main__'", "if False"), cand, 'exec'), m.__dict__)
m.job_pids = lambda x: [999000 + x['id']]
t = m.now(); base = dict(smt=False, short=False, quiet=False, low=False, after=[], cmd=['true'], env={}, cgroup='/x')
U = dict(base, id=1, name='union', ram=21.0, gpu=0, filler=False, state='running', started=t - 7000, unit='q-u', fullroom=True, late=True)
K = dict(base, id=2, name='tech_keep', ram=3.0, gpu=0, filler=False, state='running', started=t - 90000, unit='q-k', emkeep=True)
F = dict(base, id=3, name='card_filler', ram=6.0, gpu=600, gshared=['f94', 5800], filler=True, yields=True, state='running', started=t - 600, unit='q-f')
L = dict(base, id=4, name='low_job', ram=3.0, gpu=0, filler=False, low=True, state='running', started=t - 300, unit='q-l')
jobs = [U, K, F, L]; ok = True
def check(n, c):
    global ok; ok &= bool(c); print(('PASS ' if c else 'FAIL ') + n)
m.mem_avail_gb = lambda: 2.7; m.emergency_stop(jobs)
check('nothing at 2.7 GB', not any(x.get('requeue') for x in jobs))
m.mem_avail_gb = lambda: 2.3; m.emergency_stop(jobs)
check('union untouched', not U.get('requeue') and 1000 + 999000 not in kills)
check('emkeep job untouched', not K.get('requeue') and 999002 not in kills)
check('card filler stopped and held', F.get('requeue') and F.get('memhold') == [1] and 999003 in kills)
check('low job stopped', L.get('requeue') and 999004 in kills)
check('scope stops sent', sum('stop' in r for r in rec) == 2)
print('ALL PASS' if ok else 'SOME FAILED'); shutil.rmtree(d)
