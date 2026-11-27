import os, sys, types, subprocess
cand = '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/q_cand39.py'
real_run = subprocess.run
def frun(cmd, *a, **k):
    c = cmd if isinstance(cmd, list) else [cmd]
    if c[0] in ('nvidia-smi',) or (c[0] == 'systemctl' and any(x in c for x in ('show', 'is-active', 'status'))): return real_run(cmd, *a, **k)
    return subprocess.CompletedProcess(cmd, 0, '' if k.get('text') else b'', '' if k.get('text') else b'')
subprocess.run = frun; subprocess.Popen = lambda *a, **k: None; os.kill = lambda *a: None
m = types.ModuleType('qp'); m.__file__ = cand
exec(compile(open(cand).read().replace("if __name__ == '__main__'", "if False"), cand, 'exec'), m.__dict__)
jobs = m.load(); F = [x for x in jobs if x['name'] == sys.argv[1]][0]
print('idle', m.idle_seconds(jobs), 'guest', m.guest_seconds(jobs))
for x in jobs:
    if x['state'] == 'running': print(x['name'], x['corelist'], x.get('cpus'), x['smt'], x.get('low'), x.get('short'), x.get('idle_cpus'), x.get('gpu'))
