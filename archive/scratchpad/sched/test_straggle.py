# 2026-11-25 22:30 scheduling agent: straggle_tick on a synthetic cross-play (2 workers on 4 cores, one ended), and wk_sample
# on the live cross-play job's real processes (read only)
import os, sys, types, subprocess, time, json
cand = sys.argv[1]
real_run = subprocess.run
def frun(cmd, *a, **k):
    c = cmd if isinstance(cmd, list) else [cmd]
    if c[0] in ('nvidia-smi',): return real_run(cmd, *a, **k)
    return subprocess.CompletedProcess(cmd, 0, '' if k.get('text') else b'', '' if k.get('text') else b'')
subprocess.run = frun; subprocess.Popen = lambda *a, **k: None; os.kill = lambda *a: None
m = types.ModuleType('qp'); m.__file__ = cand
exec(compile(open(cand).read().replace("if __name__ == '__main__'", "if False"), cand, 'exec'), m.__dict__)
t = time.time()
X = dict(id=1, state='running', name='X', kind='tech', value=63, timed=True, corelist=[0, 2, 3, 6], smt=True, cpus=[0, 1, 4, 5, 6, 7, 12, 13], cores=4, pid=999999, cgroup='/nonexistent',
         wk_max=2, wk_cores=4, wk_h=[[t - 600 + 30 * i, 1] for i in range(21)])
Q = dict(id=2, state='queued', name='Q', kind='data', value=64, cores=2, wait='cores: needs 2, 0 free', after=[])
jobs = [X, Q]; m.straggle_tick(jobs); print('strag_k', X.get('strag_k'), 'corelist', X['corelist'])
X['wk_h'][-1][1] = 2; X.pop('strag_k'); m.straggle_tick(jobs); print('a worker back at 2 in the window: strag_k', X.get('strag_k'))
m.shrink(X, 2); print('after shrink', X['corelist'], X['cpus'], X['cores'])
# wk_sample on the live job
J = [j for j in json.load(open('runs/q/jobs.json')) if isinstance(j, dict) and j.get('name') == 'tech_1125_141523_2543217'][0]
J = dict(J); J.pop('_pc', None); J.pop('_pc_t', None)
m.wk_sample(J, time.time()); time.sleep(31); m.wk_sample(J, time.time()); print('live cross-play busy workers', J['wk_h'], 'pids', len(J['_pc']))
