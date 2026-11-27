#!/bin/bash
# flip11.sh (Lean 2026-11-26): the 110 flipped games of stack4st11nd2_own26880_1 replayed one by one, arm and stack4n base,
# with --srclog, as tech A's flip13/replay1.sh. Each .out line must equal line G of the pairtest's treat.out.
M=/mnt/steamlibrary/g2048math; P=$M/pairtest; D=$M/lean_flip11; mkdir -p $D
cd /home/amipo/workspace/Glass-of-water/g2048; for v in $(env | grep -oE "^(G2048|PLAYER)_[A-Z0-9_]*" | grep -vE "^G2048_(GPUW|GPUCHUNK|GPUWAIT)$"); do unset $v; done  # the planner's shared-card variables stay
G=$(grep -E "^(gained|lost)" $P/stack4st11nd2_own26880_1/flips.txt | cut -d' ' -f2- | tr ' ' '\n' | grep . | sort -n)
t0=$(date +%s)
for pass in 1 2; do for g in $G; do for side in a b; do [ -s $D/$side$g.src ] && [ -s $D/$side$g.out ] && continue
  [ $side = a ] && C=runs/player_stack4st11nd2.conf || C=runs/player_stack4n.conf
  PLAYER_CONF=$C bash runs/player.sh 1 1 $D/$side$g.out $M/pools/own/own26880.bin --first $g --srclog $D/$side$g.src > $D/$side$g.run 2>&1 || echo "game $side$g failed"
done; done; done
echo "replays in $(( $(date +%s) - t0 )) s"
python3 - <<'PY'
P='/mnt/steamlibrary/g2048math/pairtest/'; D='/mnt/steamlibrary/g2048math/lean_flip11/'
G=sorted(int(x) for l in open(P+'stack4st11nd2_own26880_1/flips.txt') if l.split()[0] in ('gained','lost') for x in l.split()[1:])
R={'a':open(P+'stack4st11nd2_own26880_1/treat.out').read().splitlines(),'b':open(P+'stack4n_own26880_1/treat.out').read().splitlines()}
ok=bad=miss=0
for g in G:
    for s in 'ab':
        try: o=open(f'{D}{s}{g}.out').read().splitlines()[0]
        except (FileNotFoundError, IndexError): miss+=1; continue
        if o==R[s][g]: ok+=1
        else: bad+=1; print('DIFFERS', s, g)
print(f'byte check: {ok} replays equal their pairtest line, {bad} differ, {miss} missing')
PY
