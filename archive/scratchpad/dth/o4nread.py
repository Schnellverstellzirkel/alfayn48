# networks agent 2026-11-26: H against C game by game on the out-of-sample bases (stack4n base)
import sys, os
D = sys.argv[1]; seeds = [int(sys.argv[2])] if len(sys.argv) > 2 else range(30010, 30026); n = fg = cw = hw = gain = lost = 0
for s in seeds:
    if not os.path.exists(f'{D}/s{s}.H.out'): continue
    C = open(f'{D}/s{s}.C.out').read().splitlines(); H = open(f'{D}/s{s}.H.out').read().splitlines(); assert len(C) == len(H)
    for c, h in zip(C, H):
        n += 1; a, b = c.split()[0] == '1', h.split()[0] == '1'; cw += a; hw += b
        if c != h: fg += 1; gain += b and not a; lost += a and not b
d = (hw - cw) / max(n, 1) * 100; se = ((gain + lost) ** 0.5) / max(n, 1) * 100
print(('seed %d: ' % seeds[0] if len(seeds) == 1 else 'all: ') + f'{n} games | C {cw / max(n, 1) * 100:.2f}% | H {hw / max(n, 1) * 100:.2f}% | games that differ {fg} | gained {gain} lost {lost} | H minus C {d:+.2f} +- {se:.2f} points')
