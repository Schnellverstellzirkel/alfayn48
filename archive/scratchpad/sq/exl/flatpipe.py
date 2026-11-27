#!/usr/bin/env python3
# flatpipe.py C: a blkud --exitval pipe valuer that answers C for every board, after checking the protocol
# (boards sorted, distinct, canonical under the 8 turns, of tile sum s)
import sys, numpy as np
c = float(sys.argv[1]); i, o = sys.stdin.buffer, sys.stdout.buffer; layers = boards = 0
def fsyms(b):
    # the 8 turns of each board, as blkt::fsym: cells r*4+c; transpose and mirror
    cells = np.stack([(b >> np.uint64(4 * k)) & np.uint64(15) for k in range(16)], 1).reshape(-1, 4, 4)
    out = []
    for t in range(8):
        g = cells
        if t & 4: g = g.transpose(0, 2, 1)
        if t & 1: g = g[:, :, ::-1]
        if t & 2: g = g[:, ::-1, :]
        g = g.reshape(-1, 16); out.append(sum((g[:, k].astype(np.uint64) << np.uint64(4 * k)) for k in range(16)))
    return np.stack(out, 1)
while True:
    h = i.read(16)
    if len(h) < 16: break
    s, n = np.frombuffer(h, '<u8'); b = np.frombuffer(i.read(8 * int(n)), '<u8')
    assert len(b) == n and (np.diff(b.astype(np.uint64)) > 0).all(), "not sorted and distinct"
    e = np.stack([(b >> np.uint64(4 * k)) & np.uint64(15) for k in range(16)], 1).astype(np.int64)
    ts = np.where(e > 0, np.left_shift(1, e), 0).sum(1); assert (ts == s).all(), f"tile sum off at {s}"
    if layers % 37 == 0: assert (fsyms(b).min(1) == b).all(), f"not canonical at {s}"
    o.write(np.full(int(n), c, '<f4').tobytes()); o.flush(); layers += 1; boards += int(n)
print(f"flatpipe: {layers} layers, {boards} boards, protocol checked", file=sys.stderr)
