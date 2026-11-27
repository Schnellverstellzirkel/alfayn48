import sys, re, os
N = sys.argv[1]; pre = sys.argv[2]
for tag in sys.argv[3:]:
    ps, lg = f'{N}/{pre}_{tag}.ps', f'{N}/{pre}_{tag}.log'
    if not os.path.exists(ps) or not os.path.exists(lg): continue
    d = {}
    for l in open(ps):
        f = l.strip().split(',')
        if len(f) > 3 and f[0].replace('.', '').isdigit(): d[f[2].split(':')[0]] = float(f[0])
    L = open(lg).read(); m = re.search(r'(\d+) requests to the GPU, (\d+) chance nodes per request, ([\d.]+) s since the GPU was ready, the server busy ([\d.]+) s', L)
    if not m or 'cycles' not in d: continue
    nodes = int(m[1]) * int(m[2]); pl = float(m[3]); cpu = d['task-clock'] / 1e3
    print(f"{tag}: play {pl:.1f} s, {500 * 3600 / pl:.0f} games/h, CPU {cpu:.1f} s ({cpu / 500:.3f} s/game), {m[1]} requests, nodes {nodes / 1e6:.0f} M, cycles/node {d['cycles'] / nodes:.0f}, "
          f"DRAM fills/node {d['ls_any_fills_from_sys.dram_io_all'] / nodes:.2f}, demand fills beyond L2/node {d['ls_dmnd_fills_from_sys.all'] / nodes:.1f}, IPC {d['instructions'] / d['cycles']:.2f}, card busy {m[4]} s")
