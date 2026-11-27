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
print('avail', round(m.mem_avail_gb(), 2), 'room', round(m.room_total(jobs, m.growth_room, [F]), 2), 'mem_left', round(m.mem_left(jobs, [F]), 2), 'low_for', m.low_for(F, jobs))
print('client_own', m.client_own(F, jobs), 'cceil', round(m.cceil(F, jobs), 2), 'prof', m.client_prof(jobs, F['gshared'][0]), 'gkeys', m.gkeys(jobs))
for x in jobs:
    if x['state'] == 'running' and not x.get('filler') and not x.get('requeue'): print('  room', x['name'], round(m.room_total([x], m.growth_room, [F]), 2), 'rmem', round(x.get('rmem', 0), 2))
