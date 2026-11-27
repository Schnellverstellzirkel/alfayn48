# 2026-11-25 20:25 scheduling agent: the 20:12:21 case. A card filler on a guest thread (no core) and a 4-core heavy waiter
# with 2 cores free: heavy_make_room and evict_fillers must not stop the filler (cand61); with 4 free cores they must.
import os, sys, types, subprocess, time
cand = sys.argv[1]
real_run = subprocess.run
def frun(cmd, *a, **k):
    c = cmd if isinstance(cmd, list) else [cmd]
    if c[0] in ('nvidia-smi',): return real_run(cmd, *a, **k)
    return subprocess.CompletedProcess(cmd, 0, '' if k.get('text') else b'', '' if k.get('text') else b'')
subprocess.run = frun; subprocess.Popen = lambda *a, **k: None; os.kill = lambda *a: None
m = types.ModuleType('qp'); m.__file__ = cand
exec(compile(open(cand).read().replace("if __name__ == '__main__'", "if False"), cand, 'exec'), m.__dict__)
m.mem_left = lambda jobs, extra=(): 3.5; m.decl_left = lambda jobs, extra=(): m.HEAVY_MARGIN - 0.5; m.low_for = lambda j, jobs: 4.0
t = time.time()
def state(busy):
    run = [dict(id=i + 1, state='running', name=f'r{i}', kind='tech', value=70, corelist=[c], smt=True, cpus=[2 * c, 2 * c + 1], ram=2, gpu=0, started=t - 999, timed=True) for i, c in enumerate(busy)]
    F = dict(id=50, state='running', name='F', kind='speed', value=20, filler=True, yields=True, unit='u', corelist=[], idle_cpus=[15], cpus=[15], ram=6, gpu=600, gshared=['f94', 5800], rmem=1.5, mem=1.5, started=t - 600)
    W = dict(id=60, state='queued', name='W', kind='math', value=60, cores=4, smt=True, ram=8, gpu=0, added=t - 999, after=[])
    return run + [F], F, W
for busy in ([0, 1, 2, 3, 4, 5], [0, 1, 2, 3]):
    jobs, F, W = state(busy)
    jobs.append(W)
    print(f"free cores {len(m.free_cores(jobs))}: yield_helps {m.yield_helps(W, jobs) if hasattr(m, 'yield_helps') else '-'}, heavy_make_room {m.heavy_make_room(W, jobs)}", end='')
    F.pop('requeue', None); F.pop('yhold', None)
    print(f", evict_fillers {m.evict_fillers(W, jobs)}")
# the claim path: a GPU waiter, 2 cores free, a value-30 job of its own role holds 3 cores (claim takes 2 of them)
jobs, F, W = state([0, 1, 2])
L = dict(id=70, state='running', name='L', kind='math', value=30, corelist=[3, 4, 5], smt=True, cpus=[6, 7, 8, 9, 10, 11], ram=2, gpu=0, started=t - 999)
W['gpu'] = 600; jobs += [L, W]
print(f"GPU waiter, free cores {len(m.free_cores(jobs))}, claimable from L: yield_helps {m.yield_helps(W, jobs)}, claim_plan need {m.claim_plan(W, jobs)[0]}")
L['value'] = 90
print(f"same with L at value 90 (claim refuses): yield_helps {m.yield_helps(W, jobs)}")
