# 2026-11-26 scheduling agent: the live state, then math_1126_003948 and tech_1126_015842 end. data_1126_013253 (7 cores) has
# 6 free cores; the card filler speed_1126_000852 holds core 6 and the card client net_1126_001358 core 0
import os, sys, types, subprocess, time, json, copy
cand = sys.argv[1]
subprocess.run = lambda cmd, *a, **k: subprocess.CompletedProcess(cmd, 0, '' if k.get('text') else b'', '' if k.get('text') else b'')
subprocess.Popen = lambda *a, **k: None; os.kill = lambda *a: None
m = types.ModuleType('qp'); m.__file__ = cand
exec(compile(open(cand).read().replace("if __name__ == '__main__'", "if False"), cand, 'exec'), m.__dict__)
m.repin = lambda *a, **k: None; m.scope_ctl = lambda *a, **k: True; m.mem_avail_gb = lambda: 22.0
jobs = [j for j in json.load(open('/home/amipo/workspace/Glass-of-water/g2048/runs/q/jobs.json')) if isinstance(j, dict) and j['state'] in ('running', 'queued')]
by = {j['name']: j for j in jobs}
for n in ('math_1126_003948_2746961', 'tech_1126_015842_3332408'):
    if n in by: by[n]['state'] = 'done'
D = by['data_1126_013253_3155943']
print('running:', [(x['name'][:24], x['corelist'], x.get('idle_cpus')) for x in jobs if x['state'] == 'running'])
print('free', m.free_cores(jobs), 'data why_not:', (m.why_not(D, jobs) or 'None')[:90])
r = m.why_not(D, jobs)
if r and r.startswith('cores'):
    ok = m.pause_fillers(D['cores'] - len(m.free_cores(jobs)), jobs, D['name']) or m.unboost(D['cores'], jobs, D['name']) or m.gather_cores(D, jobs) or (hasattr(m, 'card_step_off') and m.card_step_off(D, jobs))
    print('give-way:', ok, 'free', m.free_cores(jobs), 'data why_not after:', (m.why_not(D, jobs) or 'None')[:90])
print('running after:', [(x['name'][:24], x['corelist'], x.get('idle_cpus')) for x in jobs if x['state'] == 'running'])
if hasattr(m, 'core_reserved'):
    m.RESERVED['name'] = D['name']; print('a guest moves back onto a free core while data waits:', not m.core_reserved(jobs))
