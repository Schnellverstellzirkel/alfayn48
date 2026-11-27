"""2048 reel: build the 1080x1920 60 fps video from the voice lines, the replays and the GPU training captures.

Inputs: voice/v1..vN.wav (lines in ../../docs/whatif-2048-voiceover.md), ../out/replays_*/ (games recorded by the
play tool), ../out/mosaic_main and ../out/mosaic_atomic (each game's biggest tile, per kernel launch, from train_gpu
G2048_DUMP), ../runs/*.csv (training logs). Usage: build.py [FIRST_S LAST_S] renders a range into out/preview.mp4."""
import json, os, re, subprocess, sys
import numpy as np
from PIL import Image, ImageDraw
from viz import *
from mosaic import Mosaic, LUT

OUT = os.path.join(HERE, "out"); os.makedirs(OUT, exist_ok=True)
G = os.path.abspath(os.path.join(HERE, ".."))
W, H, FPS = 1080, 1920, 60
F_CAP, F_CHIP, F_BIG, F_MID, F_SMALL = font("SemiBold", 54), font("SemiBold", 40), font("Bold", 170), font("Bold", 72), font("Medium", 34)
WHITE, ORANGE, TEAL, GREEN, RED, VIOLET, GREY = (245, 245, 248), (255, 160, 60), (60, 200, 220), (90, 220, 120), (255, 80, 90), (150, 110, 255), (70, 76, 96)
SQ_Y = 270
CAP_Y = 1380
CFG = json.load(open(os.path.join(HERE, "config.json")))
# chart colours: readable on the dark background, one per tile
CHART = {11: (237, 194, 46), 12: (205, 205, 215), 13: (80, 140, 240), 14: (200, 95, 230), 15: (255, 255, 255)}

# ---------------- timeline ----------------
lines = [re.sub(r"^\d+\.\s*", "", l).strip() for l in open(os.path.join(ROOT, "docs", "whatif-2048-voiceover.md"))
         if re.match(r"^\d+\.\s", l)]
NL = 0
while NL < len(lines) and os.path.exists(os.path.join(HERE, "voice", "v%d.wav" % (NL + 1))): NL += 1
lines = lines[:NL]
durs = [float(subprocess.run(["ffprobe", "-v", "error", "-show_entries", "format=duration", "-of", "csv=p=0",
                              os.path.join(HERE, "voice", "v%d.wav" % (i + 1))], capture_output=True, text=True).stdout)
        for i in range(NL)]
GAP = 0.4
starts = []; t = 0.3
for d in durs: starts.append(t); t += d + GAP
END = t + 1.6
N = int(END * FPS)
def beat(tt):
    for i in range(NL - 1, -1, -1):
        if tt >= starts[i] - GAP / 2: return i
    return 0
def local(tt, i): return tt - starts[i]

# ---------------- captions ----------------
FUNC = {"the", "a", "an", "of", "to", "in", "on", "at", "for", "with", "over", "and", "but", "so", "that", "which",
        "is", "has", "my", "its", "this", "one", "about", "than", "from", "by", "would", "be", "it", "all", "each", "every"}
SPLIT_BEFORE = {"on", "in", "with", "over", "that", "which", "and", "but", "so", "because", "before", "instead",
                "while", "to", "at", "all"}
def chunks(text, maxc=50):
    parts = [p.strip() for p in re.split(r"(?<=[.,?:])\s+", text) if p.strip()]
    out = []
    def split(p):
        if len(p) <= maxc: return [p]
        ws = p.split(); best = None
        for k in range(2, len(ws) - 1):
            if ws[k].lower() in SPLIT_BEFORE and ws[k - 1].lower().strip(",") not in FUNC:
                sc = abs(len(" ".join(ws[:k])) - len(p) / 2)
                if best is None or sc < best[0]: best = (sc, k)
        if best is None:
            k = len(ws) // 2
            while k > 1 and ws[k - 1].lower() in FUNC: k -= 1
            best = (0, k)
        k = best[1]
        return split(" ".join(ws[:k])) + split(" ".join(ws[k:]))
    for p in parts: out += split(p)
    merged = []
    for c in out:
        if merged and (len(c) < 16 or len(merged[-1]) < 16) and len(merged[-1]) + len(c) + 1 <= maxc + 6:
            merged[-1] += " " + c
        else: merged.append(c)
    return merged
CAPS = []
for i, l in enumerate(lines):
    cs = chunks(l); tot = sum(len(c) for c in cs); t0 = starts[i]
    for c in cs:
        d = durs[i] * len(c) / tot; CAPS.append((t0, t0 + d, c)); t0 += d
def wrap(c, f, maxw):
    if f.getlength(c) <= maxw and len(c) < 30: return [c]
    ws = c.split(); best = None
    for k in range(1, len(ws)):
        a, b = " ".join(ws[:k]), " ".join(ws[k:])
        wa, wb = f.getlength(a), f.getlength(b)
        if wa <= maxw and wb <= maxw:
            sc = abs(wa - wb)
            if best is None or sc < best[0]: best = (sc, [a, b])
    return best[1] if best else [c]

# ---------------- helpers ----------------
def chip(dr, x, y, text, col, f=F_CHIP, anchor="la"):
    l, tp, r, b = dr.textbbox((x, y), text, font=f, anchor=anchor)
    dr.rounded_rectangle((l - 22, tp - 14, r + 22, b + 16), 18, fill=(10, 12, 18))
    dr.rounded_rectangle((l - 22, tp - 14, l - 14, b + 16), 4, fill=col)
    dr.text((x, y), text, font=f, fill=WHITE, anchor=anchor)
def ease(u): u = min(max(u, 0.0), 1.0); return u * u * (3 - 2 * u)
def sq(): return Image.new("RGB", (1080, 1080), BG)

def bars(rows, u, unit, title=None, maxv=None):
    """rows: (label, value, colour, text). u: 0..1 grow"""
    im = sq(); dr = ImageDraw.Draw(im)
    maxv = maxv or max(r[1] for r in rows)
    y0 = 300 if len(rows) <= 4 else 240
    step = 180 if len(rows) <= 4 else 150
    if title: dr.text((540, y0 - 120), title, font=F_MID, fill=WHITE, anchor="mm")
    for k, (lab, v, col, txt) in enumerate(rows):
        a = ease(u * len(rows) - k * 0.7)
        y = y0 + k * step
        dr.text((70, y), lab, font=font("SemiBold", 46), fill=(235, 235, 240))
        wbar = max(10, 900 * v / maxv) * a
        if wbar >= 4: dr.rounded_rectangle((70, y + 60, 70 + wbar, y + 130), int(min(14, wbar / 2 - 1)), fill=col)
        if a > 0.05:
            tx = 70 + wbar + 22
            if tx + F_MID.getlength(txt) < 1050:
                dr.text((tx, y + 95), txt, font=F_MID, fill=WHITE, anchor="lm")
            else:
                dr.text((70 + wbar - 20, y + 95), txt, font=F_MID, fill=(16, 18, 26), anchor="rm")
    return im

# ---------------- data ----------------
REPLAY = load_replay(os.path.join(G, CFG["replay"]))
MOS = Mosaic("mosaic_main"); MOS_AT = Mosaic("mosaic_atomic")
def csv_rows(name):
    rows = [l.strip().split(",") for l in open(os.path.join(G, "runs", name + ".csv"))]
    hdr = rows[0]; return [dict(zip(hdr, map(float, r))) for r in rows[1:] if r[0] != "secs"]
FILM = csv_rows("film_main")
def film_at(ts, key):
    xs = [r["secs"] for r in FILM]; ys = [r[key] for r in FILM]
    return float(np.interp(ts, xs, ys)) if ts >= xs[0] else 0.0
def boards_at(m, ts):
    k = int(np.clip(np.searchsorted(m.t, ts), 0, len(m.t) - 1))
    raw = np.fromfile(os.path.join(m.d, "b%05d.bin" % k), np.uint64)
    return raw.reshape(32, 32)

# reward of each step in the replay (merge points), for popups
def step_reward(b, d):
    moves, merged = track(b, d)
    a = after(b, d); return sum(1 << ((a >> (4 * c)) & 0xF) for c in merged)

# ---------------- beats ----------------
def b_hook(u, d):
    """whole game, fast-forward with an accelerating clock"""
    im = sq(); n = len(REPLAY)
    k = int((n - 1) * min(1.0, (u / (0.92 * d))) ** 2.0)
    b = REPLAY[k][3] if k < n - 1 else REPLAY[-1][3]
    draw_board(im, 90, 120, 900, b)
    dr = ImageDraw.Draw(im)
    chip(dr, 70, 60 - 20, "move %s" % format(k + 1, ","), TEAL)
    mx = 1 << max_exp(b)
    chip(dr, 1010, 60 - 20, "biggest tile: %s" % format(mx, ","), ORANGE, anchor="ra")
    return im

def b_reward(u, d):
    """first moves at normal speed, with the merge points"""
    im = sq(); per = 0.42
    k = min(int(u / per), len(REPLAY) - 1); v = (u - k * per) / per
    b, dd, a, nb = REPLAY[k]
    draw_slide(im, 90, 150, 900, b, dd, v, nb)
    dr = ImageDraw.Draw(im)
    tot = sum(step_reward(REPLAY[j][0], REPLAY[j][1]) for j in range(k))
    r = step_reward(b, dd)
    if r and v > 0.55:
        al = 1 - (v - 0.55) / 0.45
        dr.text((900, 110 - 30 * (v - 0.55)), "+%d" % r, font=F_MID, fill=(int(90 + 160 * al), int(220 * al + 30), int(120 * al + 30)), anchor="rm")
    chip(dr, 70, 40, "reward = points of each merge", GREEN)
    chip(dr, 1010, 40, "total %d" % (tot + (r if v > 0.55 else 0)), TEAL, anchor="ra")
    return im

PATS = ["012456", "456789", "012345", "234569", "01259a", "345678", "134567", "01489a"]
PCOL = [(255, 120, 80), (80, 200, 255), (140, 240, 120), (255, 210, 70), (220, 110, 255), (255, 100, 170), (90, 240, 220), (200, 200, 255)]
def tuple_board(im, x0, y0, size, b, cells_hl, col, alpha=1.0):
    draw_board(im, x0, y0, size, b)
    ov = Image.new("RGBA", im.size, (0, 0, 0, 0)); od = ImageDraw.Draw(ov)
    gap, s = board_geom(size)
    for c in cells_hl:
        r, cc = divmod(c, 4)
        x = x0 + gap + cc * (s + gap); y = y0 + gap + r * (s + gap)
        od.rounded_rectangle((x - gap * 0.4, y - gap * 0.4, x + s + gap * 0.4, y + s + gap * 0.4), int(s * 0.14),
                             outline=col + (int(255 * alpha),), width=max(3, int(size / 90)), fill=col + (int(70 * alpha),))
    im.paste(ov, (0, 0), ov)
def sym_cells(cells, k):
    """cell indices of a pattern under the k-th of the 8 rotations/mirrors"""
    out = []
    for c in cells:
        r, cc = divmod(c, 4)
        if k & 4: r, cc = cc, r
        if k & 1: cc = 3 - cc
        if k & 2: r = 3 - r
        out.append(4 * r + cc)
    return out
import netval
NET_K = 1800
def net_diagram(u, d, td=False):
    """the real n-tuple network on one afterstate: 8 groups of 6 cells -> 8 weight tables (one row each, x 8 symmetries)
    -> one output neuron that adds the 64 weights. td=True adds the TD update with real numbers."""
    im = sq(); dr = ImageDraw.Draw(im)
    b0, dd, a, nb = REPLAY[NET_K]
    L = netval.lookups(a); V = sum(l[3] for l in L)
    bx, by, bs = 60, 70, 330
    TY0, TY1 = 500, 800
    colx = [70 + k * 122 for k in range(8)]; CW = 92
    SX, SY, SR = 540, 950, 52
    # phases
    if td: pg, ps, po = 8, 1.0, 1.0
    else:
        pg = min(8.0, u / (0.42 * d) * 8)               # groups appear one by one
        ps = ease((u - 0.45 * d) / (0.15 * d))          # the other 7 symmetries
        po = ease((u - 0.62 * d) / (0.15 * d))          # output neuron
    kcur = min(7, int(pg)) if pg < 8 else None
    hl = [int(c, 16) for c in netval.PATS[kcur]] if kcur is not None else []
    if kcur is not None: tuple_board(im, bx, by, bs, a, hl, PCOL[kcur])
    else: draw_board(im, bx, by, bs, a)
    dr = ImageDraw.Draw(im)
    dr.text((bx + bs / 2, by + bs + 34), "input: board after the move", font=F_SMALL, fill=(190, 194, 210), anchor="mm")
    # tables
    for k in range(8):
        x = colx[k]
        dr.rounded_rectangle((x, TY0, x + CW, TY1), 12, fill=(26, 30, 44), outline=PCOL[k] if k < pg else GREY, width=3)
        dr.text((x + CW / 2, TY0 - 26), "table %d" % (k + 1), font=font("Medium", 26), fill=WHITE if k < pg else (120, 124, 140), anchor="mm")
    dr.text((540, TY1 + 30), "each table: 16^6 = 16.8 M weights, one per tile combination", font=font("Medium", 28), fill=(170, 174, 190), anchor="mm")
    # selected rows
    for (p, sidx, idx, w) in L:
        if p >= pg: continue
        if sidx > 0 and ps <= sidx / 8: continue
        y = TY0 + 8 + (TY1 - TY0 - 16) * idx / 16 ** 6
        dr.line((colx[p] + 6, y, colx[p] + CW - 6, y), fill=PCOL[p], width=4)
    # wire from the highlighted group to its table, and the group's index
    if kcur is not None:
        g = np.array(netval.grid(a)).reshape(-1)
        cx = np.mean([bx + bs * ((c % 4) + 0.5) / 4 for c in hl]); cy = np.mean([by + bs * ((c // 4) + 0.5) / 4 for c in hl])
        dr.line((cx, cy, colx[kcur] + CW / 2, TY0), fill=PCOL[kcur], width=4)
        idx = [l for l in L if l[0] == kcur and l[1] == 0][0][2]
        tiles = " ".join(str(1 << int(g[int(c, 16)])) if g[int(c, 16)] else "empty" for c in netval.PATS[kcur])
        dr.text((430, 110), "group %d: 6 cells" % (kcur + 1), font=F_CHIP, fill=PCOL[kcur])
        dr.text((430, 170), "tiles " + tiles, font=F_SMALL, fill=WHITE)
        dr.text((430, 220), "selects row %s" % format(idx, ","), font=F_SMALL, fill=WHITE)
        dr.text((430, 270), "weight %+.1f" % [l for l in L if l[0] == kcur and l[1] == 0][0][3], font=F_SMALL, fill=WHITE)
    elif not td:
        dr.text((430, 110), "8 rotations and mirrors", font=F_CHIP, fill=WHITE)
        dr.text((430, 170), "8 tables x 8 = 64 weights", font=F_SMALL, fill=WHITE)
        dr.text((430, 220), "no hidden layer:", font=F_SMALL, fill=(190, 194, 210))
        dr.text((430, 265), "one output neuron adds them", font=F_SMALL, fill=(190, 194, 210))
    # output neuron
    if po > 0:
        for k in range(8):
            dr.line((colx[k] + CW / 2, TY1 + 62, SX, SY - SR), fill=tuple(int(c * po + 30 * (1 - po)) for c in PCOL[k]), width=3)
        dr.ellipse((SX - SR, SY - SR, SX + SR, SY + SR), fill=(30, 34, 50), outline=GREEN, width=5)
        dr.text((SX, SY), "+", font=F_MID, fill=GREEN, anchor="mm")
        if not td:
            dr.text((SX + 80, SY - 22), "value = %s" % format(int(round(V)), ","), font=F_CHIP, fill=WHITE, anchor="lm")
            dr.text((SX + 80, SY + 26), "predicted future score", font=F_SMALL, fill=(190, 194, 210), anchor="lm")
            dr.text((SX - 80, SY), "537 MB", font=F_CHIP, fill=ORANGE, anchor="rm")
    if td: td_panel(im, dr, u, d, a, V, L, colx, CW, TY0, TY1, SX, SY, SR)
    return im
def td_panel(im, dr, u, d, a, V, L, colx, CW, TY0, TY1, SX, SY, SR):
    b2, d2, a2, nb2 = REPLAY[NET_K + 1]
    r2 = step_reward(b2, d2); V2 = netval.value(a2)
    err = r2 + V2 - V
    p1 = ease(u / (0.25 * d)); p2 = ease((u - 0.3 * d) / (0.2 * d)); p3 = ease((u - 0.55 * d) / (0.2 * d))
    dr.rectangle((420, 60, 1080, 400), fill=BG)
    dr.text((440, 90), "value now: %s" % format(int(round(V)), ","), font=F_SMALL, fill=WHITE)
    if p1 > 0:
        dr.text((440, 145), "next move: reward %+d" % r2, font=F_SMALL, fill=GREEN)
        dr.text((440, 195), "value of next board: %s" % format(int(round(V2)), ","), font=F_SMALL, fill=WHITE)
    if p2 > 0:
        dr.text((440, 260), "error = %d + %s - %s" % (r2, format(int(round(V2)), ","), format(int(round(V)), ",")), font=F_SMALL, fill=(190, 194, 210))
        dr.text((440, 305), "= %+.0f" % err, font=F_CHIP, fill=ORANGE)
    if p3 > 0:
        dr.text((SX + 80, SY - 22), "each of the 64 weights", font=F_SMALL, fill=WHITE, anchor="lm")
        dr.text((SX + 80, SY + 24), "+= 0.0016 x error = %+.2f" % (0.0016 * err), font=F_SMALL, fill=ORANGE, anchor="lm")
        fl = 0.5 + 0.5 * np.sin(u * 12)
        for (p, sidx, idx, w) in L:
            y = TY0 + 8 + (TY1 - TY0 - 16) * idx / 16 ** 6
            dr.line((colx[p] + 2, y, colx[p] + CW - 2, y), fill=tuple(int(255 * fl + c * (1 - fl)) for c in PCOL[p]), width=6)
_VCACHE = {}
def b_predict(u, d):
    """a real game; under it, the network's prediction of the points this board will still earn"""
    im = sq(); per = 0.6
    k = min(NET_K + int(u / per), len(REPLAY) - 1); v = (u - (k - NET_K) * per) / per
    b, dd, a, nb = REPLAY[k]
    draw_slide(im, 190, 60, 700, b, dd, v, nb)
    key = a if v > 0.6 else REPLAY[k - 1][2]
    if key not in _VCACHE: _VCACHE[key] = netval.value(key)
    dr = ImageDraw.Draw(im)
    dr.text((540, 850), "predicted future points", font=F_CHIP, fill=(200, 204, 215), anchor="mm")
    dr.text((540, 950), format(int(round(_VCACHE[key])), ","), font=font("Bold", 110), fill=GREEN, anchor="mm")
    return im

def mosaic_zoom(ts, z):
    """z = number of games across (1..256), log zoom from one board to the mosaic, centred on the top-left games"""
    im = sq()
    if z <= 32:
        bs = boards_at(MOS, ts)
        n = int(np.ceil(z)); cell = 1080 / z
        for r in range(n):
            for c in range(n):
                x, y = c * cell, r * cell
                if cell >= 60:
                    draw_board(im, x + cell * 0.04, y + cell * 0.04, cell * 0.92, int(bs[r, c]))
                else:
                    # tiny boards: 4x4 coloured cells
                    arr = np.array([(int(bs[r, c]) >> (4 * i)) & 0xF for i in range(16)]).reshape(4, 4)
                    t = Image.fromarray(LUT[arr]).resize((max(1, int(cell * 0.9)), max(1, int(cell * 0.9))), Image.NEAREST)
                    im.paste(t, (int(x + cell * 0.05), int(y + cell * 0.05)))
    if z > 16:
        a, _ = MOS.frame_at(ts)
        n = int(np.ceil(z))
        crop = LUT[a[:n, :n]]
        m = Image.fromarray(crop).resize((int(1080 * n / z), int(1080 * n / z)), Image.NEAREST).crop((0, 0, 1080, 1080))
        if z < 32: m = Image.blend(im, m, (z - 16) / 16)
        im = m
    return im
def b_gpu(u, d):
    z = float(np.exp(np.log(256) * ease(u / (0.85 * d))))
    im = mosaic_zoom(40 + u * 1.5, z)
    dr = ImageDraw.Draw(im)
    ng = int(min(65536, round(z) ** 2)); chip(dr, 70, 40, "%s game%s on screen" % (format(ng, ","), "" if ng == 1 else "s"), TEAL)
    if u > 0.5 * d: chip(dr, 70, 132, "34 M moves/s, one weight table", ORANGE)
    return im

def b_cpu(u, d):
    rows = [("CPU, 1 thread", 2.2, GREY, "2.2"), ("CPU, 16 threads, AVX2", 19.6, (120, 130, 160), "19.6"),
            ("CPU, 16 threads, AVX-512", 19.9, (150, 160, 190), "19.9"), ("GPU, RTX 4060 laptop", 74, GREEN, "74")]
    return bars(rows, u / (0.6 * d), "", "million learning moves per second (4x6 network)")

FILM_AT = csv_rows("film_atomic")
def b_atomic(u, d):
    """same first seconds of training: plain writes (collisions overwrite) against atomic adds"""
    ts = 0.3 + u / d * 16
    rows = [("plain writes", film_at(ts, "avg_score"), GREEN, format(int(film_at(ts, "avg_score")), ",")),
            ("atomic adds", 0.0, RED, "0")]
    im = bars(rows, 1.0, "", "average score", maxv=60000)
    dr = ImageDraw.Draw(im)
    chip(dr, 70, 40, "training time %.0f s" % ts, TEAL)
    if u > 0.25 * d:
        dr.text((540, 800), "atomic: weights = NaN", font=F_MID, fill=RED, anchor="mm")
    return im

def b_minute(u, d):
    """share of games reaching each tile, during the first minute of training (bar chart)"""
    ts = min(62.0, u / (0.9 * d) * 62.0)
    rows = [(str(1 << e), film_at(ts, "p%d" % (1 << e)), CHART[e], "%d%%" % round(film_at(ts, "p%d" % (1 << e))))
            for e in (11, 12, 13, 14)]
    im = bars(rows, 1.0, "", "games reaching", maxv=100)
    dr = ImageDraw.Draw(im)
    chip(dr, 70, 40, "training time %d:%02d" % (int(ts) // 60, int(ts) % 60), TEAL)
    return im

SHARE10 = [0.142, 0.056, 0.054, 0.139, 0.056, 0.005, 0.005, 0.055, 0.049, 0.005, 0.006, 0.052, 0.142, 0.051, 0.048, 0.134]
SHARE60 = [0.184, 0.033, 0.031, 0.190, 0.031, 0.004, 0.005, 0.034, 0.029, 0.004, 0.005, 0.031, 0.182, 0.028, 0.029, 0.180]
def heat(im, x0, y0, size, share, title):
    dr = ImageDraw.Draw(im)
    gap, s = board_geom(size)
    dr.rounded_rectangle((x0, y0, x0 + size, y0 + size), 16, fill=BOARD)
    for i, v in enumerate(share):
        r, c = divmod(i, 4)
        x = x0 + gap + c * (s + gap); y = y0 + gap + r * (s + gap)
        k = min(1.0, v / 0.2)
        col = tuple(int(EMPTY[j] + (ORANGE[j] - EMPTY[j]) * k) for j in range(3))
        dr.rounded_rectangle((x, y, x + s, y + s), 10, fill=col)
        dr.text((x + s / 2, y + s / 2), "%d%%" % round(v * 100), font=font("Bold", int(s * 0.3)), fill=WHITE if k < 0.6 else (20, 20, 28), anchor="mm")
    dr.text((x0 + size / 2, y0 - 50), title, font=F_CHIP, fill=WHITE, anchor="mm")
CORNER_K = 1790
def b_corner(u, d):
    """an example game: the biggest tile stays in its corner, the next biggest beside it; then the statistics"""
    if u < 0.5 * d:
        im = sq(); per = 0.45
        k = min(CORNER_K + int(u / per), len(REPLAY) - 1); v = (u - (k - CORNER_K) * per) / per
        b, dd, a, nb = REPLAY[k]
        draw_slide(im, 140, 150, 800, b, dd, v, nb)
        dr = ImageDraw.Draw(im)
        cs = cells(b); m = max(cs); i = cs.index(m)
        gap, s = board_geom(800)
        x = 140 + gap + (i % 4) * (s + gap); y = 150 + gap + (i // 4) * (s + gap)
        dr.rounded_rectangle((x - 10, y - 10, x + s + 10, y + s + 10), 26, outline=TEAL, width=8)
        chip(dr, 70, 40, "biggest tile in the corner", TEAL)
        return im
    rows = [("10 s of training", 56, ORANGE, "56%"), ("1 min of training", 74, GREEN, "74%")]
    return bars(rows, (u - 0.5 * d) / (0.3 * d), "", "biggest tile in a corner", maxv=100)

def b_rewards(u, d):
    rows = [("reward = merge points", 58.7, TEAL, "59%"), ("reward = +1 per move", 58.7, GREEN, "59%"),
            ("reward = empty cells", 59.4, VIOLET, "59%"), ("reward = new record tile", 55.3, RED, "55%")]
    return bars(rows, u / (0.6 * d), "", "games reaching 8192", maxv=70)

def chained_runs():
    """the training runs one after another, on an axis of billions of learning moves (fresh games only)"""
    out, marks, off = [], [], 0.0
    for name, t_end, label in CFG["segments"]:
        rows = [r for r in csv_rows(name) if r["secs"] <= t_end and r["secs"] >= 12]
        if label: marks.append((off, label))
        for r in rows: out.append((off + r["moves"] / 1e9, r))
        off += rows[-1]["moves"] / 1e9
    return out, marks
def b_curve(u, d):
    pts_all, marks = chained_runs()
    xs = np.array([p[0] for p in pts_all]); xmax = xs[-1]
    im = sq(); dr = ImageDraw.Draw(im)
    x0, y0, x1, y1 = 120, 200, 1010, 880
    dr.line((x0, y1, x1, y1), fill=GREY, width=3); dr.line((x0, y0, x0, y1), fill=GREY, width=3)
    for k in (0, 50, 100):
        y = y1 - (y1 - y0) * k / 100
        dr.text((x0 - 16, y), "%d%%" % k, font=F_SMALL, fill=(170, 174, 190), anchor="rm")
        if k: dr.line((x0, y, x1, y), fill=(34, 38, 54), width=1)
    step = 10 if xmax > 40 else 5
    for m in range(0, int(xmax) + 1, step):
        x = x0 + (x1 - x0) * m / xmax
        dr.text((x, y1 + 30), "%d" % m, font=F_SMALL, fill=(170, 174, 190), anchor="mm")
    dr.text((540, y1 + 85), "billions of moves", font=F_CHIP, fill=(200, 204, 215), anchor="mm")
    reveal = ease(u / (0.8 * d))
    n = max(2, int(len(xs) * reveal))
    for j, (mx, lab) in enumerate(marks):
        if mx <= xs[n - 1]:
            x = x0 + (x1 - x0) * mx / xmax
            dr.line((x, y0, x, y1), fill=(110, 116, 140), width=3)
            ty = y1 - 60 - 60 * j
            if x + 14 + F_SMALL.getlength(lab) < 1060: dr.text((x + 14, ty), lab, font=F_SMALL, fill=WHITE, anchor="lm")
            else: dr.text((x - 14, ty), lab, font=F_SMALL, fill=WHITE, anchor="rm")
    for key, col, lab in (("p8192", CHART[13], "8192"), ("p16384", CHART[14], "16384"), ("p32768", WHITE, "32768")):
        ys = np.array([p[1][key] for p in pts_all])
        ys = np.convolve(np.pad(ys, 3, mode="edge"), np.ones(7) / 7, mode="valid")
        pts = [(x0 + (x1 - x0) * xs[i] / xmax, y1 - (y1 - y0) * ys[i] / 100) for i in range(n)]
        dr.line(pts, fill=col, width=6)
        lx = 160 + ["p8192", "p16384", "p32768"].index(key) * 420
        if key != "p32768": dr.rounded_rectangle((lx, 150, lx + 36, 186), 8, fill=col)
        dr.text((lx + 50, 168), lab + ": " + ("%.0f%%" % ys[n - 1]), font=F_CHIP, fill=WHITE, anchor="lm") if key != "p32768" else None
    if reveal > 0.97:
        dr.text((540, 70), "32768: 106 games of 1.7 million", font=F_CHIP, fill=WHITE, anchor="mm")
    return im

def b_wall(u, d):
    """why it stalls: moves it survives after a 16384 against moves a second 16384 needs"""
    rows = [("moves left after a 16384", 4718, RED, "4,700"),
            ("moves for a second 16384", 7450, ORANGE, "7,500")]
    im = bars(rows, u / (0.55 * d), "", "", maxv=8200)
    return im

def b_search(u, d):
    """expectimax: my 4 moves, then the random tile in every empty cell, then my moves again"""
    im = sq(); dr = ImageDraw.Draw(im)
    b = REPLAY[min(len(REPLAY) - 1, 2400)][0]
    draw_board(im, 400, 40, 280, b)
    a1 = ease(u / (0.25 * d)); a2 = ease((u - 0.35 * d) / (0.25 * d))
    names = ["left", "right", "up", "down"]
    for k in range(4):
        x = 25 + k * 265; y = 420
        if a1 > 0:
            dr.line((540, 320, x + 115, y - 50), fill=(150, 156, 180), width=5)
            aa = after(b, k)
            if aa != b: draw_board(im, x, y, 230, aa)
            else: dr.text((x + 115, y + 115), "illegal", font=F_CHIP, fill=(150, 150, 160), anchor="mm")
            dr.text((x + 115, y - 28), names[k], font=F_CHIP, fill=WHITE, anchor="mm")
    if a2 > 0:
        k0 = next(k for k in range(4) if after(b, k) != b)
        aa = after(b, k0)
        empt = [i for i in range(16) if not (aa >> (4 * i)) & 0xF][:3]
        x0k = 25 + k0 * 265 + 115
        for j, c in enumerate(empt):
            x = 60 + j * 340; y = 780
            dr.line((x0k, 655, x + 120, y), fill=(150, 156, 180), width=4)
            draw_board(im, x, y, 240, aa | (1 << (4 * c)))
    chip(dr, 70, 40, "my move", TEAL)
    if a2 > 0: chip(dr, 70, 700, "random new tile", ORANGE)
    return im

def b_result(u, d):
    """the best game with search, fast-forward to its biggest tile, with the measured rates"""
    im = b_hook(u, d); dr = ImageDraw.Draw(im)
    chip(dr, 1010, 1040, "32768: 3 of 256 games", ORANGE, anchor="rm")
    return im

def b_record(u, d):
    """my result against the best published programs: 32768 first, then 65536"""
    if u < 0.45 * d:
        rows = [("this network", 1.2, TEAL, "1.2%"), ("best RL program", 72, GREEN, "72%"), ("best program overall", 80.5, ORANGE, "80.5%")]
        return bars(rows, u / (0.3 * d), "", "games reaching 32768", maxv=100)
    rows = [("this network", 0.0, TEAL, "0"), ("best RL program", 0.02, GREEN, "0.02%"), ("best program overall", 3.5, ORANGE, "3.5%")]
    return bars(rows, (u - 0.45 * d) / (0.3 * d), "", "games reaching 65536", maxv=4)

BEATS = [b_hook, b_reward, b_predict, b_gpu, b_cpu, b_atomic, b_minute, b_corner, b_rewards, b_curve, b_wall, b_search, b_result, b_record]

def frame(f):
    tt = f / FPS
    b = beat(tt); u = local(tt, b); d = durs[b]
    canvas = Image.new("RGB", (W, H), BG)
    sqi = BEATS[b](max(0.0, u), d) if b < len(BEATS) else sq()
    canvas.paste(sqi, (0, SQ_Y))
    dr = ImageDraw.Draw(canvas)
    dr.text((540, 125), "An AI teaches itself", font=F_MID, fill=WHITE, anchor="mm")
    dr.text((540, 205), "2048 and beyond", font=F_MID, fill=ORANGE, anchor="mm")
    for (a, e, c) in CAPS:
        if a <= tt < e:
            for k, l in enumerate(wrap(c, F_CAP, 960)):
                dr.text((540, CAP_Y + 20 + k * 70), l, font=F_CAP, fill=WHITE, anchor="ma", stroke_width=3, stroke_fill=(0, 0, 0))
            break
    return canvas

if __name__ == "__main__":
    a, b = (float(sys.argv[1]), float(sys.argv[2])) if len(sys.argv) > 2 else (0, END)
    f0, f1 = int(a * FPS), min(N, int(b * FPS))
    name = "preview.mp4" if len(sys.argv) > 2 else "video.mp4"
    enc = subprocess.Popen(["ffmpeg", "-v", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", "%dx%d" % (W, H),
                            "-r", str(FPS), "-i", "-", "-c:v", "libx264", "-preset", "medium", "-crf", "17",
                            "-pix_fmt", "yuv420p", os.path.join(OUT, name)], stdin=subprocess.PIPE)
    for f in range(f0, f1):
        enc.stdin.write(frame(f).tobytes())
        if f % 600 == 0: print("frame", f, "/", f1, flush=True)
    enc.stdin.close(); enc.wait()
    if name == "video.mp4":
        json.dump({"starts": starts, "durs": durs, "end": END}, open(os.path.join(OUT, "timeline.json"), "w"))
    print("done", name, "%.1f s" % ((f1 - f0) / FPS))
