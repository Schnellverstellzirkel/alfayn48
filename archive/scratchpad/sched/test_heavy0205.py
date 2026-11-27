# 2026-11-26 scheduling agent: replay of 02:05:52. jobs.json of 02:08 set back: net_1125_222954 queued, the jobs added after
# 02:05:52 removed, speed_1126_020148 (the card filler that ended at 02:05:51) gone, math_1126_003948 on [3, 5, 6],
# net_1126_001358 on [0, 1] (boost 1), MemAvailable 18.1 GB (util.jsonl 02:05:44) plus the filler's 1.5 GB real.
import os, sys, types, subprocess, time, json, copy
cand = sys.argv[1]
real_run = subprocess.run
def frun(cmd, *a, **k):
    return subprocess.CompletedProcess(cmd, 0, '' if k.get('text') else b'', '' if k.get('text') else b'')
subprocess.run = frun; subprocess.Popen = lambda *a, **k: None; os.kill = lambda *a: None
m = types.ModuleType('qp'); m.__file__ = cand
exec(compile(open(cand).read().replace("if __name__ == '__main__'", "if False"), cand, 'exec'), m.__dict__)
T0 = time.mktime(time.strptime('2026-11-26 02:05:52', '%Y-%m-%d %H:%M:%S'))
AV = float(os.environ.get('AV', 19.6))
m.now = lambda: T0; m.mem_avail_gb = lambda: AV; m.repin = lambda *a, **k: None
J = json.load(open('/home/amipo/workspace/Glass-of-water/g2048/runs/q/jobs.json'))
jobs = []
for j in J:
    if not isinstance(j, dict) or j['state'] not in ('running', 'queued', 'failed'): continue
    if j['name'] == 'net_1125_222954_1730068':
        j = dict(j, state='queued', wait='heavy order: data_1126_013253_3155943 (value 73) waits on the heavy guard and goes first')
        for k in ('started', 'ended', 'corelist', 'cpus', 'pid'): j.pop(k, None)
    elif j['state'] == 'failed': continue
    if j.get('added', 0) > T0 or (j.get('started') or 0) > T0: continue
    if j['name'] == 'math_1126_003948_2746961': j['corelist'] = [3, 5, 6]; j['cpus'] = m.job_cpus(j)
    if j['name'] == 'net_1126_001358_2549881': j['corelist'] = [0, 1]; j['boost'] = 1; j['cpus'] = m.job_cpus(j)
    jobs.append(j)
by = {j['name']: j for j in jobs}
N, D = by['net_1125_222954_1730068'], by['data_1126_013253_3155943']
print('running:', [(j['name'][:22], j['corelist'], j['ram'], m.est_wall(j)) for j in jobs if j['state'] == 'running'])
print('queued:', [(j['name'][:22], j['cores'], j['ram'], j['value'], (j.get('wait') or '')[:30]) for j in jobs if j['state'] == 'queued'])
print('free cores', m.free_cores(jobs))
lack = max(m.HEAVY_MARGIN - m.decl_left(jobs, [D]), m.low_for(D, jobs) - m.mem_left(jobs, [D]))
sh = m.mem_shadow(D, jobs)
print(f"data lack {lack:.2f} GB, mem_shadow {sh if sh is None else time.strftime('%H:%M:%S', time.localtime(sh))}, est net {m.est_wall(N)}")
print('heavy_backfill_ok(net, data):', m.heavy_backfill_ok(N, D, jobs))
print('heavy_block(net):', m.heavy_block(N, jobs))
print('why_not(net):', m.why_not(N, jobs))
# after a start of net: data's lack
N2 = copy.deepcopy(N); N2.update(state='running', corelist=[2, 1], started=T0, rmem=0.5, mem=0.5)
j2 = [x for x in jobs if x is not N] + [N2]
print(f"data after net starts: mem_left {m.mem_left(j2, [D]):.2f}, decl_left {m.decl_left(j2, [D]):.2f}")
# the plan loop in its order (why_not, the cores give-way, first and the backfill), as the daemon runs it
def plan(jobs, show):
    first = None; held = m.held_cores(jobs); ch = m.card_hours(jobs); started = []
    for j in sorted((x for x in jobs if x['state'] == 'queued'), key=lambda x: (bool(x.get('filler')), -x['value'], not x.get('gpu'), ch.get(x.get('kind'), 0.0) if m.cardmib(x) >= m.CARD_MIN_GPU else held.get(x.get('kind'), 0), x['id'])):
        r = m.why_not(j, jobs)
        if r and not j.get('filler') and not (j.get('short') or j.get('quiet') or j.get('low')) and r.startswith('cores'):
            g = getattr(m, 'gather_cores', lambda j, jobs: False)
            if m.pause_fillers(j['cores'] - len(m.free_cores(jobs)), jobs, j['name']) or m.unboost(j['cores'], jobs, j['name']) or g(j, jobs): r = m.why_not(j, jobs)
        if r is None and first and not j['gpu'] and not j.get('filler') and not j.get('short') and not j.get('quiet'):
            if m.backfill_ok(j, first, jobs): print('   backfill', j['name'])
            else: r = f'{first} has waited and goes first'
        if r and r.startswith('cores') and not first and m.now() - j['added'] > m.AGE: first = j['name']
        if hasattr(m, 'heavy_reserve') and r and r.startswith('heavy:') and not first and m.heavy_reserve(j, jobs): first = j['name']
        j['wait'] = r
        if j['name'] in show: print(f"   {j['name'][:24]}: {r[:110] if r else 'STARTS'} (first {first})")
        if r is None: started.append(j['name']); return started   # one start a tick is enough for the test
    return started
print('--- plan loop')
for av in [float(a) for a in os.environ.get('AVS', '18.6 19.0 19.6 20.5').split()]:
    m.mem_avail_gb = lambda av=av: av
    jj = copy.deepcopy(jobs)
    print(f"AV {av}: starts {plan(jj, {'data_1126_013253_3155943', 'net_1125_222954_1730068', 'math_1126_015624_3317548'})}")
