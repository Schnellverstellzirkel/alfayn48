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
import time
H = [x for x in jobs if x['name'] == 'math_1124_183046_3579671'][0]
print('lack', m.HEAVY_MARGIN - m.decl_left(jobs, [H]), m.low_for(H, jobs) - m.mem_left(jobs, [H]))
for x in jobs:
    if x['state'] != 'running': continue
    e = m.est_wall(x); print(x['name'], 'filler' if x.get('filler') else '', 'req' if x.get('requeue') else '', 'est', e, 'end', e and time.strftime('%H:%M', time.localtime(max(m.now(), x['started'] + e))), 'frees', round(x.get('rmem', x.get('mem', 0.0)) + m.decl_room(x), 2))
