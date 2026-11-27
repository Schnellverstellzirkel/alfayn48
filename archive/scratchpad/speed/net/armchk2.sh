#!/bin/bash
# armchk2.sh (architecture agent, 2026-11-24): luck --arms with per-arm search options (--armopt NAME:FLAG=VALUE) against separate runs
# with those options, byte for byte. N/luck_arms2, live conf (FLIGHT 1024), split28672 seed 1 base, 24 games, --follow at LO 30720 for all.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_BIN=$N/luck_arms2; D=$M/traces/reread/split28672_1; P=$M/pools/own/split28672.bin; G=24; L=30720
F="$D/base.tr:$D/base.out:$L"; head -$G $D/base.out > $N/a2_ref.out
sep() { local nm=$1 conf=$2 drop=$3; shift 3; PLAYER_CONF=$conf PLAYER_DROP="$drop" bash runs/player.sh $G 1 $N/a2_sep_$nm.out $P --follow $F "$@" > /dev/null 2>&1; }
C=runs/player.conf; t1=$(date +%s)
sep base $C ""; sep c03 $N/pc_c03.conf ""; sep pe5 $N/pc_pe5.conf ""; sep cf $C "" --cfull 30720:2:0.0; sep cfd $C "" --cfull 30720:2:0.0 --cdanger 2000 --cdgate 2
sep ul $C "" --umloose 30720:32768:2:20; sep sh $C "" --shield 31744:2:0.02; sep ps $C "" --plysum 31744:32768:1; sep te $C "" --tend 32256:5:0.05; sep sqcf $C "sq8y" --cfull 30720:2:0.0
t2=$(date +%s)
A="--arms base:$L:- --arms c03:$L:- --arms pe5:$L:- --arms cf:$L:- --arms cfd:$L:- --arms ul:$L:- --arms sh:$L:- --arms ps:$L:- --arms te:$L:- --arms sqcf:$L:sq8y"
O="--armopt c03:cprob=0.03 --armopt pe5:plyempty=0:5,1:5,2:5 --armopt cf:cfull=30720:2:0.0 --armopt cfd:cfull=30720:2:0.0 --armopt cfd:cdanger=2000 --armopt cfd:cdgate=2"
O="$O --armopt ul:umloose=30720:32768:2:20 --armopt sh:shield=31744:2:0.02 --armopt ps:plysum=31744:32768:1 --armopt te:tend=32256:5:0.05 --armopt sqcf:cfull=30720:2:0.0"
bash runs/player.sh $G 1 $N/a2_arms.out $P --follow $F $A $O > /dev/null 2>&1; t3=$(date +%s)
echo "separate runs: $((t2 - t1)) s for 10 arms; one process: $((t3 - t2)) s"
for nm in base c03 pe5 cf cfd ul sh ps te sqcf; do s=DIFFERENT; cmp -s $N/a2_arms.$nm.out $N/a2_sep_$nm.out && s=same
  echo " arm $nm: $(wc -l < $N/a2_arms.$nm.out 2>/dev/null) lines, $s bytes as its own run ($(wc -l < $N/a2_sep_$nm.out) lines, $(cmp -s $N/a2_sep_$nm.out $N/a2_ref.out && echo "= base" || echo "differs from base"))"; done
grep -h "^--arm\|panicked" $N/a2_arms.log | head -24 | cut -c1-160; grep -h "panicked" $N/a2_sep_*.log | head -3 | cut -c1-200
echo "slot exit $(date +%H:%M)"
