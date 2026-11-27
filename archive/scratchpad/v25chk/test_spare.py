import os, sys, types, subprocess
cand = '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/q_cand43.py'
real_run = subprocess.run
def frun(cmd, *a, **k):
    c = cmd if isinstance(cmd, list) else [cmd]
    if c[0] in ('nvidia-smi',) or (c[0] == 'systemctl' and any(x in c for x in ('show', 'is-active', 'status'))): return real_run(cmd, *a, **k)
    return subprocess.CompletedProcess(cmd, 0, '' if k.get('text') else b'', '' if k.get('text') else b'')
subprocess.run = frun; subprocess.Popen = lambda *a, **k: None; os.kill = lambda *a: None
m = types.ModuleType('qp'); m.__file__ = cand
exec(compile(open(cand).read().replace("if __name__ == '__main__'", "if False"), cand, 'exec'), m.__dict__)
x = dict(state='running', corelist=[7, 6, 3, 2, 1, 0], smt=True, spare=1)
x['cpus'] = m.job_cpus(x); print('scale 1 cpus', x['cpus'], len(x['cpus']))
g = dict(state='running', corelist=[], smt=True, idle_cpus=[15], cpus=[15])
print('spare free', m.spare_seconds([x]), 'with the client', m.spare_seconds([x, g]))
y = dict(state='running', corelist=[0, 1], smt=False, spare=1); print('smt 0 job unchanged', m.job_cpus(y))
