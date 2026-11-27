import os, sys, time
sys.argv = [sys.argv[0], sys.argv[1]]; os.environ['AVS'] = ''
exec(open(os.path.dirname(os.path.abspath(__file__)) + '/test_heavy0205.py').read().split("print('running:'")[0])
by = {j['name']: j for j in jobs}; N, D = by['net_1125_222954_1730068'], by['data_1126_013253_3155943']
for x in jobs:
    if x['state'] == 'running': print(f"  {x['name'][:24]} rmem {x.get('rmem')} rpeak {x.get('rpeak')} ram {x['ram']} filler {bool(x.get('filler'))} est {m.est_wall(x)} start {time.strftime('%H:%M', time.localtime(x['started']))} room {m.decl_room(x):.2f} grow {m.growth_room(x):.2f} shared {x.get('shared')}")
for av in [16.0, 16.5, 17.0, 17.5, 18.0, 18.3, 18.6]:
    m.mem_avail_gb = lambda av=av: av
    sh = m.mem_shadow(D, jobs)
    print(f"AV {av}: data lack {m.heavy_lack(D, jobs) if hasattr(m,'heavy_lack') else 0:.2f} decl_left {m.decl_left(jobs,[D]):.2f} mem_left {m.mem_left(jobs,[D]):.2f} low {m.low_for(D,jobs)}, shadow {sh if sh is None else time.strftime('%H:%M:%S', time.localtime(sh))}, backfill_ok(net) {m.heavy_backfill_ok(N, D, jobs)}, heavy_block(data) {(m.heavy_block(D, jobs) or 'None')[:60]}")
