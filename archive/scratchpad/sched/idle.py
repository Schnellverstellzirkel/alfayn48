import json, time, collections, sys
U = [json.loads(l) for l in open('runs/q/util.jsonl')]
U = [u for u in U if 'roles' in u and u.get('busy') is not None]
H = collections.defaultdict(list)
for u in U: H[time.strftime('%m-%d %H', time.localtime(u['t']))].append(u)
print("hour     n  idle_thr  free_cores  card_job%  card>20W%  avail  paused  waits(heavy/mem/cores/filler)")
for h, us in sorted(H.items()):
    n = len(us); it = sum(u['ncpu'] - u['busy'] for u in us) / n; fc = sum(u['free_cores'] for u in us) / n
    cj = sum(1 for u in us if any(r.get('gpu', 0) > 1000 for r in u['roles'].values())) / n
    cw = sum(1 for u in us if (u.get('gpu_w') or 0) > 20) / n
    av = sum(u.get('avail', 0) for u in us) / n; pz = sum(sum(r.get('paused', 0) for r in u['roles'].values()) for u in us) / n
    w = collections.Counter()
    for u in us:
        for role, rs in u.get('queued', {}).items():
            for r in rs: w[r.split(':')[0]] += 1
    print(f"{h}  {n:3d}  {it:7.1f}  {fc:9.2f}  {cj*100:8.0f}  {cw*100:8.0f}  {av:5.1f}  {pz:5.1f}   " + ' '.join(f"{k}={v/n:.1f}" for k, v in w.most_common()))
# idle card minutes: what waited then
print("\nminutes with no card job, and what was queued for the card then:")
c = collections.Counter(); m = 0
for u in U:
    if any(r.get('gpu', 0) > 1000 for r in u['roles'].values()): continue
    m += 1
    for role, rs in u.get('queued', {}).items():
        for r in rs: c[(role, r[:40])] += 1
print(m, "minutes"); [print(f"  {v:4d}  {k}") for k, v in c.most_common(12)]
