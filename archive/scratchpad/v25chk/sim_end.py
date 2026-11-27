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
jobs = m.load(); N = {x['name']: x for x in jobs}
U = N['math_1124_162718_2422083']; free = U.get('rmem', 8.0); real = m.mem_avail_gb()
# the union ends; Lean's two lows and tech_172948 are taken as ended too (the night case), and scale 2 as ended
gone = ['math_1124_162718_2422083', 'math_1124_183515_3630077', 'math_1124_184029_3688139', 'tech_1124_172948_3024429']
for n in gone: free += N[n].get('rmem', 0.0) if n != 'math_1124_162718_2422083' else 0.0; N[n]['state'] = 'done'
m.mem_avail_gb = lambda: real + free
print('avail after the end', round(real + free, 1))
def start(j, cores):
    j['state'] = 'running'; j['corelist'] = m.free_cores(jobs)[:cores]; j['cpus'] = m.job_cpus(j); j['rmem'] = 0.0; j['mem'] = 0.0; j['started'] = m.now(); j['peak'] = 0.0
S1 = N['math_1124_183046_3579671']; P = N['data_1124_192808_52187']; C = N['speed_1124_183549_3636682']
print('scale 1:', m.why_not(S1, jobs)); start(S1, 4); print('  cores', S1['corelist'], 'cpus', S1['cpus'])
print('probe:', m.why_not(P, jobs), '| mem_left', round(m.mem_left(jobs, [P]), 2))
d8 = N['net_d8_1211001']; print('d8 filler holds', d8.get('rmem'))
