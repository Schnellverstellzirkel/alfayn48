# 2026-11-26 scheduling agent: replay of the 20:56 cycle. jobs.json of 20:58 set back: speed_1126_204956_266994 queued
# ("reserved" behind data_1126_205349), the filler speed_1126_204956_267020 queued with its yield hold to 266994
import os, sys, types, subprocess, time, json
cand = sys.argv[1]
subprocess.run = lambda cmd, *a, **k: subprocess.CompletedProcess(cmd, 0, '' if k.get('text') else b'', '' if k.get('text') else b'')
subprocess.Popen = lambda *a, **k: None; os.kill = lambda *a: None
m = types.ModuleType('qp'); m.__file__ = cand
exec(compile(open(cand).read().replace("if __name__ == '__main__'", "if False"), cand, 'exec'), m.__dict__)
T0 = time.mktime(time.strptime(os.environ.get('T0', '2026-11-26 20:56:30'), '%Y-%m-%d %H:%M:%S'))
m.now = lambda: T0; m.mem_avail_gb = lambda: float(os.environ.get('AV', 11.7)); m.gpu_now = lambda: (int(os.environ.get('GF', 2500)), [])
J = [j for j in json.load(open('/home/amipo/workspace/Glass-of-water/g2048/runs/q/jobs.json')) if isinstance(j, dict) and j['state'] in ('running', 'queued', 'cancelled')]
jobs = []
for j in J:
    if j['name'] == 'speed_1126_204956_266994':
        j = dict(j, state='queued', wait='reserved: data_1126_205349_284326 (value 70) waits for memory'); [j.pop(k, None) for k in ('started', 'corelist', 'cpus', 'pid', 'idle_cpus')]; j['corelist'] = []
    elif j['name'] == 'speed_1126_204956_267020':
        j = dict(j, state='queued', wait='card cap: 2 card clients run under v25 (two fill the card) and math_1126_204803_258494 waits for cores'); j.pop('ended', None); j['corelist'] = []
    elif j['state'] == 'cancelled': continue
    if (j.get('started') or 0) > T0 or j.get('added', 0) > T0: continue
    jobs.append(j)
by = {j['name']: j for j in jobs}
D, B, F = by['data_1126_205349_284326'], by['speed_1126_204956_266994'], by['speed_1126_204956_267020']
for x in (D, B, F): print(f"  {x['name']}: {(m.why_not(x, jobs) or 'STARTS')[:150]}")
# the cores of 20:56 are not in the 20:58 file: two cores free, and the memory where the data job fits alone but not beside a card client
m.gpu_plan_free = lambda jobs: 2000   # room on the card for one client (20:56)
fc = m.free_cores; m.free_cores = lambda jobs: [0, 1] + [c for c in fc(jobs) if c > 1]
for av in (12.5, 13.0, 13.5, 14.0):
    m.mem_avail_gb = lambda av=av: av
    print(f"AV {av}: mem_left data {m.mem_left(jobs, [D]):.1f}, beside the filler {m.mem_left(jobs, [D, F]):.1f}")
    for x in (D, B, F): print(f"  {x['name']}: {(m.why_not(x, jobs) or 'STARTS')[:150]}")
H = by.get('speed_1126_205539_292825')
if H: print(f"  {H['name']} ({H['state']}, value {H['value']}): {(m.why_not(H, jobs) or 'STARTS')[:150]}")
