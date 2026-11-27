import os, re, json, glob, time, datetime
M = "/mnt/steamlibrary/g2048math/pairtest"
t0 = time.mktime(datetime.datetime(2026, 11, 27, 0, 52).timetuple())
ch = []
for s in (1, 2, 3, 4, 5):
    d = f"{M}/stack5_empty_{s}"; ends = {}
    for o in glob.glob(d + "/t_c*.out"):
        F = int(re.search(r"t_c(\d+)\.out", o).group(1)); ends[F] = os.path.getmtime(o)
    for F, end in ends.items():
        pl = f"{d}/t_c{F}.part.log"
        if not os.path.exists(pl): continue
        txt = open(pl, errors="replace").read()
        prog = re.findall(r"progress (\d+)/250 games .*\| (\d+) s", txt)
        if not prog: continue
        T = int(prog[-1][1]); w = sum(float(x) for x in re.findall(r"found room after ([\d.]+) s", txt))
        prev = ends.get(F - 250); wall = end - prev if prev and 0 < end - prev < T + 600 else None
        st = end - (wall if wall else T)
        if st < t0: continue
        ch.append(dict(s=s, F=F, st=st, end=end, T=T, wall=wall, w=w))
ch.sort(key=lambda c: c["st"])
U = []
for l in open("runs/q/util.jsonl"):
    try: r = json.loads(l)
    except Exception: continue
    if r.get("t", 0) >= t0 - 600: U.append((r["t"], r.get("busy") or 0, r.get("gpu_util") or 0))
def avg(a, b, k):
    v = [u[k] for u in U if a <= u[0] <= b]; return sum(v) / len(v) if v else float("nan")
hh = lambda x: time.strftime("%H:%M", time.localtime(x))
for c in ch:
    ov = sum(max(0, min(c["end"], o["end"]) - max(c["st"], o["st"])) for o in ch if o is not c)
    L = c["end"] - c["st"]; c["ov"] = ov / L; c["busy"] = avg(c["st"], c["end"], 1); c["gpu"] = avg(c["st"], c["end"], 2)
    print(f"seed {c['s']} c{c['F']:>4} {hh(c['st'])}-{hh(c['end'])} wall {L/60:5.1f} min, play {c['T']/60:5.1f}, alloc wait {c['w']/60:4.1f}, paired {100*c['ov']:5.1f}%, CPU threads busy {c['busy']:4.1f}/16, card {c['gpu']:4.0f}%")
for name, g in (("alone (<10% paired)", [c for c in ch if c["ov"] < 0.1]), ("paired (>90%)", [c for c in ch if c["ov"] > 0.9])):
    if g:
        W = sorted((c["end"] - c["st"] - c["w"]) / 60 for c in g); P = sorted(c["T"] / 60 for c in g)
        print(f"{name}: {len(g)} chunks, wall less alloc waits mean {sum(W)/len(W):.2f} min (median {W[len(W)//2]:.2f}), play mean {sum(P)/len(P):.2f}, CPU busy {sum(c['busy'] for c in g)/len(g):.1f}/16, card {sum(c['gpu'] for c in g)/len(g):.0f}%")
