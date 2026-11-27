#!/bin/bash
# aschk.sh (architecture agent, 2026-11-24): --aftershock ported from techA/src_t3 into the shared luck.rs (N/luck_arms3, also an --armopt).
# own16384 seed 2 base (catalog), 24 games, --follow 16384, live conf. (1) flags off = base. (2) --aftershock 16384:31744:40:1 = A's luck_t3a
# as40 chunk 0 (techA/surv/a2/as40.0.out). (3) --arms base + as40 (by --armopt) in one process: each equals (1) and (2).
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_BIN=$N/luck_arms3; unset PLAYER_DROP; D=$M/traces/reread/own16384_2; P=$M/pools/own/own16384.bin; G=24
F="--follow $D/base.tr:$D/base.out:16384"; head -$G $D/base.out > $N/as_ref.out; head -$G $M/techA/surv/a2/as40.0.out > $N/as_a.out
bash runs/player.sh $G 2 $N/as_off.out $P $F > /dev/null 2>&1; bash runs/player.sh $G 2 $N/as_on.out $P $F --aftershock 16384:31744:40:1 > /dev/null 2>&1
bash runs/player.sh $G 2 $N/as_arms.out $P $F --arms base:16384:- --arms as40:16384:- --armopt as40:aftershock=16384:31744:40:1 > /dev/null 2>&1
c() { cmp -s $1 $2 && echo same || echo DIFFERENT; }
echo "flags off: $(wc -l < $N/as_off.out) lines, $(c $N/as_off.out $N/as_ref.out) bytes as the base"
echo "--aftershock: $(wc -l < $N/as_on.out) lines, $(c $N/as_on.out $N/as_a.out) bytes as A's as40 chunk 0 ($(c $N/as_a.out $N/as_ref.out | sed 's/same/A = base!/;s/DIFFERENT/A differs from base/'))"
echo "--arms base: $(c $N/as_arms.base.out $N/as_ref.out) as the base; --arms as40: $(c $N/as_arms.as40.out $N/as_a.out) as A's as40"
grep -h "aftershock\|panicked" $N/as_on.log $N/as_arms.log | head -4 | cut -c1-200
echo "slot exit $(date +%H:%M)"
