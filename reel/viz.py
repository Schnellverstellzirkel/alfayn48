"""Drawing helpers for the 2048 reel: boards (with sliding tiles), the tile palette, replays."""
import os
import numpy as np
from PIL import Image, ImageDraw, ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
FONTDIR = os.path.join(ROOT, "chip", "fonts")
_fc = {}
def font(w, s):
    k = (w, s)
    if k not in _fc: _fc[k] = ImageFont.truetype(os.path.join(FONTDIR, "Inter-%s.otf" % w), s)
    return _fc[k]

BG = (13, 15, 24)
BOARD = (187, 173, 160)
EMPTY = (205, 193, 180)
# the standard 2048 tile colours up to 2048, then dark colours that differ clearly from each other
PAL = {1: (238, 228, 218), 2: (237, 224, 200), 3: (242, 177, 121), 4: (245, 149, 99), 5: (246, 124, 95), 6: (246, 94, 59),
       7: (237, 207, 114), 8: (237, 204, 97), 9: (237, 200, 80), 10: (237, 197, 63), 11: (237, 194, 46),
       12: (60, 58, 50), 13: (40, 90, 170), 14: (130, 40, 150), 15: (180, 30, 40), 16: (20, 120, 90), 17: (20, 20, 20)}
def tile_col(e): return PAL.get(e, (20, 20, 20))
def text_col(e): return (119, 110, 101) if e <= 2 else (249, 246, 242)

def cells(b):
    return [(b >> (4 * i)) & 0xF for i in range(16)]

def draw_tile(dr, x, y, s, e, scale=1.0):
    if e == 0: return
    ss = s * scale; ox = x + (s - ss) / 2; oy = y + (s - ss) / 2
    dr.rounded_rectangle((ox, oy, ox + ss, oy + ss), int(ss * 0.1), fill=tile_col(e))
    v = str(1 << e)
    fs = int(ss * (0.46 if len(v) <= 2 else 0.38 if len(v) == 3 else 0.3 if len(v) == 4 else 0.24))
    if fs >= 8:
        dr.text((ox + ss / 2, oy + ss / 2 + 1), v, font=font("Bold", fs), fill=text_col(e), anchor="mm")

def board_geom(size):
    gap = size * 0.03; s = (size - 5 * gap) / 4
    return gap, s

def draw_board(img, x0, y0, size, b, pop=None, pop_scale=1.0):
    """static board; pop = set of cell indices drawn with pop_scale"""
    dr = ImageDraw.Draw(img)
    gap, s = board_geom(size)
    dr.rounded_rectangle((x0, y0, x0 + size, y0 + size), int(size * 0.035), fill=BOARD)
    for i in range(16):
        r, c = divmod(i, 4)
        x = x0 + gap + c * (s + gap); y = y0 + gap + r * (s + gap)
        dr.rounded_rectangle((x, y, x + s, y + s), int(s * 0.1), fill=EMPTY)
    cs = cells(b)
    for i in range(16):
        r, c = divmod(i, 4)
        x = x0 + gap + c * (s + gap); y = y0 + gap + r * (s + gap)
        draw_tile(dr, x, y, s, cs[i], pop_scale if pop and i in pop else 1.0)

# ---------- move tracking (which tile went where) ----------
LINES = {0: [[4 * r + c for c in range(4)] for r in range(4)],          # left: scan from col 0
         1: [[4 * r + c for c in (3, 2, 1, 0)] for r in range(4)],      # right
         2: [[4 * r + c for r in range(4)] for c in range(4)],          # up
         3: [[4 * r + c for r in (3, 2, 1, 0)] for c in range(4)]}      # down
def track(b, d):
    """returns list of (from_cell, to_cell, exponent) and the set of merged destination cells"""
    cs = cells(b); moves = []; merged = set()
    for line in LINES[d]:
        k = 0; pending = None   # (cell, exp)
        for cell in line:
            e = cs[cell]
            if e == 0: continue
            if pending and pending[1] == e and e != 15:
                moves.append((pending[0], line[k], e)); moves.append((cell, line[k], e)); merged.add(line[k]); k += 1; pending = None
            else:
                if pending: moves.append((pending[0], line[k], pending[1])); k += 1
                pending = (cell, e)
        if pending: moves.append((pending[0], line[k], pending[1]))
    return moves, merged

def which_dir(b, a):
    """direction that turns board b into afterstate a"""
    for d in range(4):
        if after(b, d) == a: return d
    return None

def after(b, d):
    moves, merged = track(b, d)
    out = 0
    for (src, dst, e) in moves:
        out &= ~(0xF << (4 * dst))
    seen = {}
    for (src, dst, e) in moves:
        seen.setdefault(dst, []).append(e)
    for dst, es in seen.items():
        e = es[0] + 1 if len(es) == 2 else es[0]
        out |= e << (4 * dst)
    return out

def draw_slide(img, x0, y0, size, b, d, u, spawn_board=None):
    """animation of move d from board b: u in [0,1]. 0-0.6 slide, 0.6-1 merge pop and new tile grow"""
    dr = ImageDraw.Draw(img)
    gap, s = board_geom(size)
    dr.rounded_rectangle((x0, y0, x0 + size, y0 + size), int(size * 0.035), fill=BOARD)
    pos = lambda i: (x0 + gap + (i % 4) * (s + gap), y0 + gap + (i // 4) * (s + gap))
    for i in range(16):
        x, y = pos(i); dr.rounded_rectangle((x, y, x + s, y + s), int(s * 0.1), fill=EMPTY)
    moves, merged = track(b, d)
    us = min(1.0, u / 0.6); us = us * (2 - us)
    if u < 0.6:
        for (src, dst, e) in moves:
            (xa, ya), (xb, yb) = pos(src), pos(dst)
            draw_tile(dr, xa + (xb - xa) * us, ya + (yb - ya) * us, s, e)
    else:
        a = after(b, d); ca = cells(a)
        k = (u - 0.6) / 0.4
        pop = 1.0 + 0.18 * np.sin(np.pi * k)
        for i in range(16):
            x, y = pos(i)
            draw_tile(dr, x, y, s, ca[i], pop if i in merged else 1.0)
        if spawn_board is not None:
            cs = cells(spawn_board)
            for i in range(16):
                if cs[i] and not ca[i]:
                    x, y = pos(i); draw_tile(dr, x, y, s, cs[i], min(1.0, k * 1.4))

def load_replay(path):
    """replay file: initial board, then (afterstate, board) pairs. Returns list of (board, dir, afterstate, next_board)"""
    xs = [int(l, 16) for l in open(path)]
    steps = []
    b = xs[0]
    for i in range(1, len(xs) - 1, 2):
        a, nb = xs[i], xs[i + 1]
        steps.append((b, which_dir(b, a), a, nb)); b = nb
    return steps

def max_exp(b): return max(cells(b))

if __name__ == "__main__":
    # self-test: render a slide sequence still
    b = 0
    for i, e in enumerate([1, 1, 2, 0, 0, 3, 3, 3, 4, 0, 4, 1, 0, 0, 0, 11]): b |= e << (4 * i)
    img = Image.new("RGB", (1200, 330), BG)
    for k, u in enumerate([0, 0.3, 0.6, 0.8, 1.0]):
        draw_slide(img, 10 + k * 238, 10, 228, b, 0, u)
    img.save(os.path.join(HERE, "out_selftest.png"))
    print(hex(after(b, 0)))
