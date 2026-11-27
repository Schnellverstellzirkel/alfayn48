import os, sys, types, subprocess
cand = '/home/amipo/workspace/Glass-of-water/g2048/runs/q.py'
real_run = subprocess.run
def frun(cmd, *a, **k):
    c = cmd if isinstance(cmd, list) else [cmd]
    if c[0] in ('nvidia-smi',) or (c[0] == 'systemctl' and any(x in c for x in ('show', 'is-active', 'status'))): return real_run(cmd, *a, **k)
    return subprocess.CompletedProcess(cmd, 0, '' if k.get('text') else b'', '' if k.get('text') else b'')
subprocess.run = frun; subprocess.Popen = lambda *a, **k: None; os.kill = lambda *a: None
m = types.ModuleType('qp'); m.__file__ = cand
exec(compile(open(cand).read().replace("if __name__ == '__main__'", "if False"), cand, 'exec'), m.__dict__)
jobs = m.load(); N = {x['name']: x for x in jobs}; real = m.mem_avail_gb(); free = 0.0
for n in sys.argv[1:]: free += N[n].get('rmem', 0.0); N[n]['state'] = 'done'
m.mem_avail_gb = lambda: real + free
J = N[os.environ.get('JOB', 'math_1124_183036_3577519')]; print('ended', sys.argv[1:], '| avail', round(real + free, 1), '| mem_left', round(m.mem_left(jobs, [J]), 2), '| idle', m.idle_seconds(jobs), '| why:', m.why_not(J, jobs))
