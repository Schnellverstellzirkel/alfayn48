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
for x in jobs:
    if x['state'] == 'running': print(f"{x['name']:28s} ram {x['ram']:5.1f} rmem {x.get('rmem', 0):5.2f} room {m.room_total([x], m.growth_room, [F]):5.2f}")
print('total', round(m.room_total(jobs, m.growth_room, [F]), 2), 'need part', round(m.mem_avail_gb() - m.room_total(jobs, m.growth_room, [F]) - m.mem_left(jobs, [F]), 2))
