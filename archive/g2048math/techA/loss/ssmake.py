# ssmake.py DUMP[,DUMP2] OUTDIR N K SEED: sample N events where our player kept (played 1), N/4 from each of stage 3 and stage 2
# crossed with the clear stepping the top tile out or not, write pool_clear.bin and pool_keep.bin (each afterstate K times) and boards.txt.
import sys, random, struct
dumps, D, N, K, seed = sys.argv[1].split(','), sys.argv[2], int(sys.argv[3]), int(sys.argv[4]), int(sys.argv[5])
ev = [l.split() + [str(j)] for j, d in enumerate(dumps) for l in open(d)]
ev = [e for e in ev if e[7] == '1' and int(e[2]) >= 2]
random.seed(seed); pick = []
for st in ('3', '2'):
    for so in ('1', '0'):
        c = [e for e in ev if e[8] == so and e[2] == st]; random.shuffle(c); pick += c[:N // 4]; print(f"stage {st} stepout {so}: {len(c)} keep events")
with open(f'{D}/boards.txt', 'w') as f:
    for j, e in enumerate(pick): f.write(f"{j} " + ' '.join(e) + "\n")
for name, col in (('clear', 5), ('keep', 6)):
    with open(f'{D}/pool_{name}.bin', 'wb') as f:
        for e in pick: f.write(struct.pack('<Q', int(e[col], 16)) * K)
print(len(ev), "keep events in stages 2-3;", len(pick), "picked")
