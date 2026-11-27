# test_card.py Q.PY (scheduling agent, 2026-11-27): the card count of 930 MiB clients beside the f94 server, on a model card
import sys, os, types, json, time, tempfile
q = tempfile.mkdtemp(prefix='tcard_', dir='/tmp/claude-1000'); os.environ['G2048_Q'] = q
json.dump({'f94': {'t': 0, 'mib': 5800}}, open(q + '/gsrv.json', 'w'))
src = open(sys.argv[1]).read().replace("if __name__ == '__main__'", "if False")
m = types.ModuleType('tc'); m.__file__ = os.path.abspath(sys.argv[1]); exec(compile(src, m.__file__, 'exec'), m.__dict__)
T = 1e9; m.now = lambda: T; ROOM = 2037
HELD = {}
def card():
    d = dict(HELD); d[700000001] = 5726; return ROOM - sum(HELD.values()), d
m.gpu_now = card; m.job_pids = lambda job: [job['pid']] if job.get('pid') else []
m.gsrv = lambda key: dict(t=T, up=True, pids=[700000001], mem=0.2)
n = [0]
def C(name, state, age=0, held=0, real=None, gbin=None, gpu=930, env=None, code=None, cmd='bash tclient.sh', old=False):
    n[0] += 1; pid = 1000 + n[0]
    j = dict(id=n[0], name=name, state=state, kind='speed', cores=1, ram=6.0, gpu=gpu, gshared=['f94', 5800], shared=['f94', 6.0], value=55, env=env or {}, cmd=cmd.split(), added=T - age - 5, after=[], filler=False)
    if state != 'queued':
        j.update(started=T - age, pid=pid, gshare_ok=True, gpu_real=real if real is not None else held, gflight='256', gpipe='6', code=code)
        j['gshape'] = 'F256|P1|C131072|Q6|L984' if old else m.gshape(j)
        if gbin: j['gbin'] = gbin
        if state == 'running' and held: HELD[pid] = held
        if state == 'done': j['ended'] = T - 10
    return j
def show(title, jobs, qn):
    j = next(x for x in jobs if x['name'] == qn)
    need = m.gpu_need(j, jobs) + m.GPU_MARGIN; pf = m.gpu_plan_free(jobs)
    print(f"{title}: card free {card()[0]}, planned free {pf}, {qn} needs {need}: {'STARTS' if need <= pf else 'waits'}  (learned {m.glearn(j, jobs)})")
V = 'luck_v43d'
print('queued shape, no binary in its env (conf of runs/player.conf):', m.gshape(C('x', 'queued')), '| with PLAYER_BIN:', m.gshape(C('x', 'queued', env={'PLAYER_BIN': '/mnt/steamlibrary/g2048math/bin/luck_v43d'})))
old = [C(f'old{i}', 'done', real=r, code=0, old=True) for i, r in enumerate((1950, 1950, 874, 702, 690))]
HELD.clear(); A = C('A', 'running', age=60, held=678, gbin=V); B = C('B', 'queued')
show('1. one young client (60 s) at 678, the 1,950 MiB runs of the morning in the list', old + [A, B], 'B')
HELD.clear(); A = C('A', 'running', age=60, held=678, gbin=V, old=True); B = C('B', 'queued')
show('1b. the same, the client started before the reload (old stored shape)', old + [A, B], 'B')
HELD.clear(); A = C('A', 'running', age=400, held=678, gbin=V); B = C('B', 'queued')
show('2. one settled client at 678', old + [A, B], 'B')
for bin_env, lab in ((None, 'binary not visible'), ({'PLAYER_BIN': '/x/luck_v43d'}, 'PLAYER_BIN=luck_v43d')):
    HELD.clear(); A = C('A', 'running', age=900, held=678, gbin=V); Bc = C('B', 'running', age=600, held=584, gbin=V); D = C('D', 'done', real=702, gbin=V, code=0)
    X = C('X', 'queued', env=bin_env)
    show(f'3. two settled clients at 678 and 584, one ended at 702; a third queued ({lab})', old + [A, Bc, D, X], 'X')
HELD.clear(); A = C('A', 'running', age=900, held=582, gbin=V); Bc = C('B', 'running', age=600, held=582, gbin=V); X = C('X', 'queued', env={'PLAYER_BIN': '/x/luck_v43d'})
show('4. two settled clients at 582 and no other sample; a third queued (PLAYER_BIN=luck_v43d)', old + [A, Bc, X], 'X')
HELD.clear(); A = C('A', 'running', age=900, held=582, gbin=V); Bc = C('B', 'running', age=600, held=582, gbin=V); X = C('X', 'queued')
show('4b. the same, binary not visible', old + [A, Bc, X], 'X')
HELD.clear(); D = C('D', 'done', real=702, gbin=V, code=0); X = C('X', 'queued', env={'PLAYER_BIN': '/x/luck_v43d'}); Y = C('Y', 'queued', env={'PLAYER_BIN': '/x/luck_v43b'})
show('5. an empty card, first client queued (PLAYER_BIN=luck_v43d)', old + [D, X, Y], 'X')
show('5b. an empty card, a luck_v43b client queued (the old 1,950 runs carry no binary)', old + [D, X, Y], 'Y')
HELD.clear(); A = C('A', 'running', age=900, held=470, gbin='luck_v24', gpu=600); Bc = C('B', 'running', age=600, held=470, gbin='luck_v24', gpu=600); Cc = C('C', 'running', age=500, held=470, gbin='luck_v24', gpu=600); X = C('X', 'queued', gpu=600, env={'PLAYER_BIN': '/x/luck_v24'})
show('6. three settled 470 MiB clients of an old binary, a fourth queued declared 600', [A, Bc, Cc, X], 'X')
