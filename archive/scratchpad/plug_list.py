import pickle
exec(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/plug_origin.py').read().split('recs = []')[0])
recs = pickle.load(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/plug_recs.pkl', 'rb'))
def u(b): return sum(int(x) << (4 * i) for i, x in enumerate(b))
out = []
for k, r in enumerate(recs):
    if r['j0'] == 0: continue
    b = tuple(int(x) for x in r['boards'][-2]); a = tuple(int(x) for x in r['afters'][-1]); P = tuple(int(x) for x in r['P'])
    emp = [i for i in range(16) if a[i] == 0]
    if not (len(emp) == 1 and emp[0] == P[3]): continue   # forced spawn into the opened slot
    safe = []
    for d in range(4):
        x = mv(b, d)
        if x == b or x == a or not frame_ok(x, P): continue
        e = [i for i in range(16) if x[i] == 0]
        if P[3] in e or plugged(x, P): continue
        safe.append((d, u(x)))
    if safe: out.append((k, u(b), u(a), r['move'][0], safe, r['won']))
pickle.dump(out, open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/plug_cases.pkl', 'wb'))
print(len(out), "forced onsets with a safe frame-keeping alternative")
open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/plug_hex.txt', 'w').write(' '.join(format(x[1], 'x') for x in out))
