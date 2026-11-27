#!/bin/bash
# tgread.sh: the tailguard arm on own16384 seed 2 against the cached live base (luckpair, every fire, byte check), and the overlap of
# its fired games with the games where dvwin would fire on the base path (dv_s2.txt).
W=/mnt/steamlibrary/g2048math/techA/free11; D=$W/tg_own2; B=/mnt/steamlibrary/g2048math/traces/reread/own16384_2/base.out
cat $D/s2_0.out $D/s2_1000.out $D/s2_2000.out $D/s2_3000.out $D/s2_4000.out $D/s2_5000.out > $D.arm.cat; wc -l $D.arm.cat
python3 /home/amipo/workspace/Glass-of-water/g2048/runs/luckpair.py $B $D.arm.cat
cd /mnt/steamlibrary/g2048math/techA/win16 && python3 dvfires.py $D /mnt/steamlibrary/g2048math/traces/reread/own16384_%s/base.out 2 > $D.fires.txt; tail -8 $D.fires.txt; echo "differ without a fire: $(grep -c DIFFERS $D.fires.txt)"
python3 - <<'PY'
import re
dv={int(l.split()[0]) for l in open('/mnt/steamlibrary/g2048math/techA/free11/dv_s2.txt')}
fired=[int(m[1]) for m in re.finditer(r'== seed 2 game (\d+):', open('/mnt/steamlibrary/g2048math/techA/free11/tg_own2.fires.txt').read())]
both=[g for g in fired if g in dv]; print(f'tailguard fired games {len(fired)}, of them with a dvwin fire on the base path {len(both)}: {both[:20]}')
PY
