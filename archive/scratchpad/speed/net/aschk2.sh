#!/bin/bash
# aschk2.sh (architecture agent, 2026-11-24): N/luck_arms4 = luck_arms3 + A's fifth --aftershock field (P, the window cprob: asprob, s_as, asin)
# + the --tend PLY check in --armopt. own16384 seed 2, 24 games, --follow 16384, live conf.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP; D=$M/traces/reread/own16384_2; P=$M/pools/own/own16384.bin; G=24
F="--follow $D/base.tr:$D/base.out:16384"; c() { cmp -s $1 $2 && echo same || echo DIFFERENT; }
r() { local bin=$1 out=$2; shift 2; PLAYER_BIN=$bin bash runs/player.sh $G 2 $N/$out.out $P $F "$@" > /dev/null 2>&1; }
r $N/luck_arms4 b4_off; r $N/luck_arms4 b4_as40 --aftershock 16384:31744:40:1; r $N/luck_arms4 b4_asp0 --aftershock 16384:31744:40:0:0
r $M/techA/luck_t3p t3p_asp0 --aftershock 16384:31744:40:0:0; r $N/luck_arms4 b4_te --tend 30720:6:0.05
r $N/luck_arms4 b4_arms --arms base:16384:- --arms as40:16384:- --arms asp0:16384:- --arms te:16384:- --armopt as40:aftershock=16384:31744:40:1 --armopt asp0:aftershock=16384:31744:40:0:0 --armopt te:tend=30720:6:0.05
echo "flags off: $(c $N/b4_off.out $N/as_ref.out) as the base"
echo "as40: $(c $N/b4_as40.out $N/as_a.out) as A's as40 chunk 0"
echo "asp0: $(c $N/b4_asp0.out $N/t3p_asp0.out) as A's luck_t3p ($(md5sum < $M/techA/luck_t3p | cut -c1-12)) on the same games ($(c $N/t3p_asp0.out $N/as_ref.out | sed 's/same/t3p = base!/;s/DIFFERENT/t3p differs from base/'))"
echo "tend 30720:6:0.05: $(c $N/b4_te.out $N/as_ref.out | sed 's/same/= base/;s/DIFFERENT/differs from base/')"
for k in base:as_ref as40:as_a asp0:t3p_asp0 te:b4_te; do echo " --arms ${k%%:*}: $(c $N/b4_arms.${k%%:*}.out $N/${k#*:}.out)"; done
grep -h "aftershock\|panicked" $N/b4_asp0.log $N/t3p_asp0.log | head -4 | cut -c1-200
echo "slot exit $(date +%H:%M)"
