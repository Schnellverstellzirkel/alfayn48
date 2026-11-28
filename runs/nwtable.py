#!/usr/bin/env python3
"""nwtable.py: a carry-window table from real play (the recipe of nwm_30720_g8h85, nwm_31744_g8h85, nwm_32256_g8h85).

  python3 runs/nwtable.py NAME --smin S --target V --home HEX [--g G] [--scap S2] [--min N] [--traces DIR...] [--away 0.85] [--ram GB] [--cores C] [--value V] [--run]

Pool: every pre-move board with tile sum in [smin, smin + 400) from the whole-game traces (t_c*.zst, boards b x b x ... 0) of the
control games (default out/fork/s1, 4,000 games of stack6, seed 1). blkud lists the arrangements of the tiles of 2^8 and more seen at
least N times, solves the real game on them exactly to the target tile (G = 8, --homew HEX: the target counts only with the home cells
as in HEX, a move away from home is worth --away), and writes the move masks to M/math2/nwm_NAME. With --run the solve is queued on
the planner (runs/q.py add), otherwise the command is printed.
"""
import argparse, glob, os, subprocess, sys
import numpy as np

M = '/mnt/steamlibrary/g2048math'
G = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def pool(dirs, lo, hi):
    res = []
    for d in dirs:
        for f in sorted(glob.glob(os.path.join(d, 't_c*.zst'))):
            a = np.frombuffer(subprocess.run(['zstd', '-dc', f], capture_output=True).stdout, dtype='<u8')
            ts = np.zeros(len(a), dtype=np.int64)
            for i in range(16):
                e = ((a >> np.uint64(4 * i)) & np.uint64(15)).astype(np.int64)
                ts += np.where(e > 0, np.left_shift(1, e), 0)
            res.append(a[(ts >= lo) & (ts < hi) & (a != 0)])
    return np.concatenate(res)


def main():
    p = argparse.ArgumentParser()
    p.add_argument('name')
    p.add_argument('--smin', type=int, required=True)
    p.add_argument('--target', type=int, required=True)
    p.add_argument('--home', required=True)
    p.add_argument('--scap', type=int)
    p.add_argument('--min', type=int, default=2)
    p.add_argument('--traces', nargs='*', default=[os.path.join(G, 'out/fork/s1')])
    p.add_argument('--away', default='0.85')
    p.add_argument('--g', type=int, default=8)
    p.add_argument('--hcap', type=int)
    p.add_argument('--ram', type=float, default=4)
    p.add_argument('--cores', type=int, default=2)
    p.add_argument('--value', type=int, default=68)
    p.add_argument('--run', action='store_true')
    a = p.parse_args()
    scap = a.scap or a.smin + 352
    wd = os.path.join(M, 'work_1128')
    pf = os.path.join(wd, f'wq_{a.name}.bin')
    b = pool(a.traces, a.smin, scap + 48)
    b.astype('<u8').tofile(pf)
    print(f'{pf}: {len(b)} boards')
    hcap = a.hcap or (1 << (a.g - 1)) + 48
    out = os.path.join(M, 'math2', f'nwm_{a.name}_g{a.g}h85')
    cmd = ['/usr/bin/time', '-f', '%e s %M KB', f'{M}/tgt_lean/release/blkud', str(a.g), pf, '--smin', str(a.smin), '--min', str(a.min),
           '--target', str(a.target), '--scap', str(scap), '--hcap', str(hcap), '--u16', '--outv', '0', '--homew', a.home,
           '--away', a.away, '--maskout', out, '--eps', '0.0002']
    if a.run:
        log = os.path.join(wd, f'nw{a.name}.log')
        q = ['python3', os.path.join(G, 'runs/q.py'), 'add', f'math_nw{a.name}_g{a.g}', '--cores', str(a.cores), '--ram', str(a.ram),
             '--value', str(a.value), '--out', log, '--err', log, '--'] + cmd
        print(subprocess.run(q, capture_output=True, text=True, cwd=G).stdout.strip())
    else:
        print(' '.join(cmd))


if __name__ == '__main__':
    main()
