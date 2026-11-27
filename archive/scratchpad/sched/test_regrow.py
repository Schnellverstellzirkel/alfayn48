# 2026-11-26 21:30 scheduling agent: regrow gives a free core to a guest card client; idle_cpus must go
import os, sys, types, subprocess, time
cand = sys.argv[1]
subprocess.run = lambda cmd, *a, **k: subprocess.CompletedProcess(cmd, 0, '' if k.get('text') else b'', '' if k.get('text') else b'')
subprocess.Popen = lambda *a, **k: None; os.kill = lambda *a: None
m = types.ModuleType('qp'); m.__file__ = cand
exec(compile(open(cand).read().replace("if __name__ == '__main__'", "if False"), cand, 'exec'), m.__dict__)
m.repin = lambda *a, **k: None; T = time.time()
A = dict(id=1, name='A', state='running', kind='math', value=65, corelist=[0, 1, 2, 3, 4, 5], cores=6, smt=True, cpus=list(range(12)), ram=5, gpu=0, started=T - 900)
C = dict(id=2, name='C', state='running', kind='speed', value=67, corelist=[], cores=1, smt=True, cpus=[5], idle_cpus=[5], ram=6, gpu=900, gshared=['f94', 5800], started=T - 300)
jobs = [A, C]; m.regrow(jobs)
print('C after regrow: corelist', C['corelist'], 'cpus', C['cpus'], 'idle_cpus', C.get('idle_cpus'))
