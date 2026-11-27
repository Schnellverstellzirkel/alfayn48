# 2026-11-26 scheduling agent: synthetic cases for cand63 (heavy backfill, the heavy head's core reservation, gather_cores)
import os, sys, types, subprocess, time
cand = sys.argv[1]
subprocess.run = lambda cmd, *a, **k: subprocess.CompletedProcess(cmd, 0, '' if k.get('text') else b'', '' if k.get('text') else b'')
subprocess.Popen = lambda *a, **k: None; os.kill = lambda *a: None
m = types.ModuleType('qp'); m.__file__ = cand
exec(compile(open(cand).read().replace("if __name__ == '__main__'", "if False"), cand, 'exec'), m.__dict__)
T = time.time(); m.now = lambda: T; m.repin = lambda *a, **k: None; m.scope_ctl = lambda *a, **k: True; m.is_d4 = lambda x: False
m.decl_room = lambda x: 1.0
def R(name, cores, age, est=None, ram=2.0, rmem=1.0, **kw):
    c = [kw.pop('c0', 0) + i for i in range(cores)]
    return dict(dict(id=hash(name) % 10000, name=name, state='running', kind='tech', value=60, corelist=c, cores=cores, smt=True, cpus=[2 * x for x in c], ram=ram, gpu=0, started=T - age, est=est, rmem=rmem, mem=rmem), **kw)
H = dict(id=1, name='H', state='queued', kind='data', value=73, cores=7, smt=True, ram=10.0, gpu=0, added=T - 2000, after=[], wait='heavy: beside x')
J = dict(id=2, name='J', state='queued', kind='net', value=62, cores=2, smt=True, ram=7.0, gpu=0, added=T - 3000, after=[], est=3000)
print('T2: the head lacks 6 GB and waits on the union (20 h, no estimate, 21 GB)')
m.heavy_lack = lambda h, jobs: 6.0
jobs = [R('union', 4, 72000, ram=21, rmem=10, fullroom=True), R('t1', 2, 600, est=1200, c0=4), H, J]
t = m.mem_shadow(H, jobs); print(f"  shadow in {(t - T) / 3600:.1f} h, J (3000 s) may pass: {m.heavy_backfill_ok(J, H, jobs)}, H reserves cores: {m.heavy_reserve(H, jobs)}")
print('T1: the 02:05:52 case: the head lacks 2.5 GB, a 7-minute tech job without an estimate holds 3 GB of room')
m.heavy_lack = lambda h, jobs: 2.5; m.decl_room = lambda x: 2.5 if x['name'] == 'tech' else 0.5
jobs = [R('card', 1, 2800, est=7200, ram=5.6, rmem=1.3), R('math', 3, 2100, est=3000, rmem=0.75, c0=3), R('tech', 2, 400, rmem=0.45, c0=6), H, J]
t = m.mem_shadow(H, jobs); print(f"  shadow in {(t - T) / 60:.0f} min, J (3000 s) may pass: {m.heavy_backfill_ok(J, H, jobs)}, a 300 s job may pass: {m.heavy_backfill_ok(dict(J, est=300), H, jobs)}, H reserves cores: {m.heavy_reserve(H, jobs)}")
print('T3: the shadow cannot be told (the running jobs free 1 GB of 9): one backfill at a time')
m.heavy_lack = lambda h, jobs: 9.0; m.decl_room = lambda x: 0.0
jobs = [R('a', 2, 100, est=600, rmem=1.0), H, J]
print(f"  shadow {m.mem_shadow(H, jobs)}, J may pass: {m.heavy_backfill_ok(J, H, jobs)}", end='')
jobs.append(R('J0', 2, 50, est=3000, ram=7.0, rmem=2.0, c0=2, hbf='H'))
print(f", with another backfill of H running: {m.heavy_backfill_ok(J, H, jobs)}")
print('T5: the reservation (H lacks 1 GB, its memory shadow 10 min away, 1 core free)')
m.heavy_lack = lambda h, jobs: 1.0; m.decl_room = lambda x: 1.0
jobs = [R('b', 4, 3000, est=3600, rmem=1.0), R('c', 3, 100, est=700, c0=4), H]
s = dict(J, ram=2.0, cores=1, est=3000)
print(f"  heavy_reserve {m.heavy_reserve(H, jobs)}, free {m.free_cores(jobs)}; a 1-core 3000 s job backfills: {m.backfill_ok(s, 'H', jobs)}, a 1-core 300 s job: {m.backfill_ok(dict(s, est=300), 'H', jobs)}, a low job: {m.backfill_ok(dict(s, low=True), 'H', jobs)}")
m.heavy_lack = lambda h, jobs: 4.0
print(f"  lacking 4 GB with the shadow 10 min away: heavy_reserve {m.heavy_reserve(H, jobs)}", end='')
jobs[1]['est'] = 7200; print(f"; with the shadow 1 h away: {m.heavy_reserve(H, jobs)}")
print('T4: a 7-core job, 5 cores free, a 1-core filler and a card client with a boost core')
F = R('F', 1, 100, filler=True, unit='u', c0=5); C = R('C', 2, 100, gpu=900, boost=1, gshared=['f94', 5800], c0=6); C['cores'] = 1
jobs = [F, C, dict(H, wait='cores')]
for x in jobs: x.setdefault('corelist', [])
fr = lambda: len(m.free_cores(jobs))
m.free_cores = (lambda orig: (lambda jobs: [c for c in range(8) if c not in {c for x in jobs if x['state'] == 'running' for c in x['corelist']}]))(m.free_cores)
print(f"  free {fr()}: pause_fillers {m.pause_fillers(7 - fr(), jobs, 'H')}, unboost {m.unboost(7, jobs, 'H')}, gather_cores {m.gather_cores(jobs[2], jobs)}, free after {fr()}")
