#!/bin/bash
# replay1.sh (tech A 2026-11-26): the 212 flipped games of st13ss1_own23552_2 replayed one by one with runs/player_st13ss1.conf
# (luck_v34, FLIGHT 256, Lean's re-solved lean_exits/st13c_ss1b64) and --srclog, as architecture's attr3.sh. Each game's out line
# must equal its line in the pairtest's t_cN.out. Waits until the mask folder is complete and has not changed for 10 minutes.
M=/mnt/steamlibrary/g2048math; X=$M/lean_exits/st13c_ss1b64; F=$M/techA/flip13; D=$F/rep1; mkdir -p $D
# (find here is bfs, which rejects -newermt '-10 minutes': the age is taken from stat instead)
until [ -f $X/meta.txt ] && [ "$(ls $X | wc -l)" -ge 62 ] && [ $(( $(date +%s) - $(find $X -printf '%T@\n' | sort -n | tail -1 | cut -d. -f1) )) -ge 600 ]; do sleep 60; done
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_BIN G2048_U6LOG
t0=$(date +%s)
for pass in 1 2; do while read g bw aw bs as; do [ -s $D/g$g.src ] && [ -s $D/g$g.out ] && continue
  PLAYER_CONF=runs/player_st13ss1.conf bash runs/player.sh 1 2 $D/g$g.out $M/pools/own/own23552.bin --first $g --srclog $D/g$g.src > $D/g$g.run 2>&1 || echo "game $g failed"
done < $F/flips.txt; done
echo "replays in $(( $(date +%s) - t0 )) s"
python3 - <<'PY'
import glob,re
P='/mnt/steamlibrary/g2048math/pairtest/st13ss1_own23552_2/'; D='/mnt/steamlibrary/g2048math/techA/flip13/rep1/'
ok=bad=miss=0
for l in open('/mnt/steamlibrary/g2048math/techA/flip13/flips.txt'):
    g=int(l.split()[0]); n=g//250*250; ref=open(f'{P}t_c{n}.out').read().splitlines()[g-n]
    try: o=open(f'{D}g{g}.out').read().splitlines()[0]
    except (FileNotFoundError, IndexError): miss+=1; continue
    if o==ref: ok+=1
    else: bad+=1; print('DIFFERS', g)
print(f'byte check: {ok} games equal their pairtest line, {bad} differ, {miss} missing')
PY
