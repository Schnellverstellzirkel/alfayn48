# st12chk2.py OUTDIR: after the board-list runs, the masks and moves on the boards where the arm leaves the control, and the
# moves a game the arm plays where the live player would play another move (on the arm's own table-5 boards).
import sys, re, numpy as np; sys.path.insert(0, "/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/adv"); from trmv import mv
od = sys.argv[1]; G = int(sys.argv[2])
def bl(f): return {x[2]: x for x in (m.split() for m in re.findall(r"blist \d+ [0-9a-f]{16} \d \d+ [01] \d+ \d+", open(f).read()))}
L, R = bl(od + "/div_live.log"), bl(od + "/div_arm.log"); div = np.load(od + "/div.npy")
ok = 0; probs = []
def spawned(after, nxt):   # nxt is after plus one new tile of 2 or 4 on an empty cell
    d = [i for i in range(16) if ((after >> (4 * i)) & 15) != ((nxt >> (4 * i)) & 15)]
    return len(d) == 1 and ((after >> (4 * d[0])) & 15) == 0 and ((nxt >> (4 * d[0])) & 15) in (1, 2)
for g, b, an, cn in div.tolist():
    k = f"{b:016x}"; l, a = L.get(k), R.get(k)
    if l is None or a is None or l[3] == "9" or a[3] == "9": probs.append((g, k, "no line")); continue
    c1 = l[4] != a[4]; c2 = spawned(mv(b, int(l[3])), cn); c3 = spawned(mv(b, int(a[3])), an); c4 = l[3] != a[3]
    if c1 and c2 and c3 and c4: ok += 1
    else: probs.append((g, k, f"masks differ {c1}, live move fits the control {c2}, arm move fits the arm {c3}, moves differ {c4}", l[3:5], a[3:5]))
print(f"st12chk2: {len(div)} boards where the arm leaves the control: {ok} with another st12i mask, the live move making the control's next board, the arm move making the arm's")
for p in probs[:10]: print("st12chk2: CHECK", p)
r = np.concatenate([np.fromfile(f, dtype=np.dtype([("b", "<u8"), ("m", "u1"), ("d", "u1"), ("s", "u1"), ("t", "u1"), ("g", "<u4")])) for f in __import__("glob").glob(od + "/rec/u6_*.bin")])
V = bl(od + "/vis_live.log"); lm = np.array([int(V[f"{b:016x}"][4]) if f"{b:016x}" in V else 255 for b in r["b"].tolist()]); lv = np.array([int(V[f"{b:016x}"][3]) if f"{b:016x}" in V else 9 for b in r["b"].tolist()])
has = (lv != 9) & (r["d"] != 9); print(f"st12chk2: {len(r)} arm visits of table-5 boards, {has.sum()} with both moves; masks differ on {((lm != r['m']) & (lm != 255)).sum() / G:.1f} a game; "
  f"the live player plays another move on {((lv != r['d']) & has).sum() / G:.2f} a game; of those, the arm's move came from st12i on {((lv != r['d']) & has & (r['t'] == 5)).sum() / G:.2f}")
