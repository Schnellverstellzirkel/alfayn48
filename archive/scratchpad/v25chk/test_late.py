import os, sys, types, subprocess
cand = '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/q_cand56.py'
real_run = subprocess.run
def frun(cmd, *a, **k):
    c = cmd if isinstance(cmd, list) else [cmd]
    if c[0] in ('nvidia-smi',) or (c[0] == 'systemctl' and any(x in c for x in ('show', 'is-active', 'status'))): return real_run(cmd, *a, **k)
    return subprocess.CompletedProcess(cmd, 0, '' if k.get('text') else b'', '' if k.get('text') else b'')
subprocess.run = frun; subprocess.Popen = lambda *a, **k: None; os.kill = lambda *a: None
m = types.ModuleType('qp'); m.__file__ = cand
exec(compile(open(cand).read().replace("if __name__ == '__main__'", "if False"), cand, 'exec'), m.__dict__)
U = dict(state='running', name='U', fullroom=True, corelist=[7, 6, 3, 2, 1, 0], smt=False, cpus=[0, 2, 4, 6, 12, 14])
T = dict(state='running', name='T', corelist=[5, 4], smt=True, cpus=[8, 9, 10, 11])
cpu = dict(name='c', cores=1, low=True); card = dict(name='g', cores=1, low=True, gshared=['f94', 5800], gpu=600)
jobs = [U, T]
print('early: cpu low', m.low_cpus(cpu, jobs), '| card', m.low_cpus(card, jobs))
U['late'] = True
print('late:  cpu low', m.low_cpus(cpu, jobs), '| card', m.low_cpus(card, jobs), '| late threads', sorted(m.late_seconds(jobs)))
