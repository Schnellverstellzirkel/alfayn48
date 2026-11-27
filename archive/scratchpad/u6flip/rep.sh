#!/bin/bash
# rep.sh (networks agent 2026-11-26): the 138 flipped games of stack4u6_own26880_1 (uni6x sums1 arm, 49 gained, 89 lost against
# stack4n_own26880_1) replayed one by one in both arms (runs/player_stack4n.conf and runs/player_stack4u6.conf, own26880 seed 1)
# with --srclog. Each game's out line must equal its pairtest line (byte check at the end).
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; D=$S/u6flip/rep; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_BIN G2048_U6LOG; t0=$(date +%s)
for pass in 1 2; do while read g bw aw; do for arm in stack4n stack4u6; do [ -s $D/${arm}_$g.src ] && [ -s $D/${arm}_$g.out ] && continue
  PLAYER_CONF=runs/player_$arm.conf bash runs/player.sh 1 1 $D/${arm}_$g.out $M/pools/own/own26880.bin --first $g --srclog $D/${arm}_$g.src > $D/${arm}_$g.run 2>&1 || echo "game $arm $g failed"
done; done < $S/u6flip/flips.txt; done
echo "replays in $(( $(date +%s) - t0 )) s"
python3 - <<'PY'
D='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/u6flip/'
ok=bad=miss=0
for l in open(D+'flips.txt'):
    g=int(l.split()[0]); n=g//250*250
    for arm,pt in (('stack4n','stack4n_own26880_1'),('stack4u6','stack4u6_own26880_1')):
        ref=open(f'/mnt/steamlibrary/g2048math/pairtest/{pt}/t_c{n}.out').read().splitlines()[g-n]
        try: o=open(f'{D}rep/{arm}_{g}.out').read().splitlines()[0]
        except (FileNotFoundError, IndexError): miss+=1; continue
        if o==ref: ok+=1
        else: bad+=1; print('DIFFERS', arm, g)
print(f'byte check: {ok} games equal their pairtest line, {bad} differ, {miss} missing')
PY
