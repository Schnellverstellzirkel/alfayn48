import time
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
jobs = m.load(); F = [x for x in jobs if x['name'] == sys.argv[1]][0]
for n in sys.argv[1:]:
    J = [x for x in jobs if x['name'] == n][0]
    print(n, '| mem_left', round(m.mem_left(jobs, [J]), 2), '| decl_left', round(m.decl_left(jobs, [J]), 2), '| why:', m.why_not(J, jobs))
R = m.reserved_head(jobs); print('reserved head', R and R['name'], 'shadow', R and m.res_shadow(R, jobs) and time.strftime('%H:%M', time.localtime(m.res_shadow(R, jobs))), 'cores', R and m.shadow_time(R, jobs), 'mem', R and m.mem_shadow(R, jobs))
