#!/bin/bash
# cutarm.sh UNTIL GROUP (architecture agent, 2026-11-23, THEORY 9.86, coordinator 19:45): the CUT / OFF leaf penalty (G2048_LEAFCUT, N/luck_cut =
# shared src + src/repr_cut.rs) as paired arms with --follow. GROUP cut: pool own/split28672, LO 27648 (a leaf of a board under 27648 cannot reach
# the 28672 gate in 6 plies), arms CUT x1 and x2 (OFF 0). GROUP off: pool own/own23552, LO 23552, arms OFF x1 and x2 (CUT 0). Penalties in f94
# points from N/cutarm.pts (CLO CHI OLO OHI at 1x: win probability x mean f94 value of the stage, cutcheck). 5000 games, seed 51, live conf.
# Base once with --trace --tracex --srclog; each arm first played in full on 30 games, which must equal the first 30 lines of its --follow run.
# Read: luckfit base against arm, stageout, and the first move where the arm's game leaves the base's, by the arm's choosing layer (srclog).
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math; END=$1; GR=$2
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_CONF=$N/player_live7.conf PLAYER_BIN=$N/luck_cut; unset G2048_LEAFCUT
read CLO CHI OLO OHI < $N/cutarm.pts; G=5000; SD=51
case $GR in cut) P=$M/pools/own/split28672.bin; LO=27648; A1="$CLO:$CHI:0:0"; A2="$(echo "2*$CLO" | bc):$(echo "2*$CHI" | bc):0:0";;
            off) P=$M/pools/own/own23552.bin; LO=23552; A1="0:0:$OLO:$OHI"; A2="0:0:$(echo "2*$OLO" | bc):$(echo "2*$OHI" | bc)";; *) exit 2;; esac
D=$N/ca_$GR; mkdir -p $D; exec 9> $D/lock; flock -n 9 || { echo "another slot holds $GR"; exit 0; }
left() { echo $(( END - $(date +%s) )); }
if [ ! -s $D/base.out ]; then [ $(left) -lt 3000 ] && { echo "no time for the base"; exit 0; }
  timeout $(( $(left) - 5 )) bash runs/player.sh $G $SD $D/base.part.out $P --trace $D/base.tr --tracex --srclog $D/base.src > /dev/null 2>&1 \
    && [ $(wc -l < $D/base.part.out) -eq $G ] && mv $D/base.part.out $D/base.out || { echo "base stopped at $(date +%H:%M)"; exit 0; }; echo "base done $(date +%H:%M)"; fi
for k in 1 2; do eval A=\$A$k; [ -s $D/arm$k.out ] && continue; [ $(left) -lt 2400 ] && { echo "no time for arm $k"; break; }
  if [ ! -e $D/arm$k.ok ]; then G2048_LEAFCUT=$A bash runs/player.sh 30 $SD $D/chk$k.full.out $P > /dev/null 2>&1
    G2048_LEAFCUT=$A bash runs/player.sh 30 $SD $D/chk$k.fol.out $P --follow $D/base.tr:$D/base.out:$LO > /dev/null 2>&1
    cmp -s $D/chk$k.full.out $D/chk$k.fol.out && touch $D/arm$k.ok && echo "arm $k ($A): full = --follow on 30 games" || { echo "arm $k ($A): full and --follow DIFFER, arm skipped"; continue; }; fi
  timeout $(( $(left) - 5 )) env G2048_LEAFCUT=$A bash runs/player.sh $G $SD $D/arm$k.part.out $P --follow $D/base.tr:$D/base.out:$LO --srclog $D/arm$k.src > /dev/null 2>&1 \
    && [ $(wc -l < $D/arm$k.part.out) -eq $G ] && mv $D/arm$k.part.out $D/arm$k.out && echo "arm $k ($A) done $(date +%H:%M)" || echo "arm $k stopped at $(date +%H:%M)"; done
for k in 1 2; do [ -s $D/arm$k.out ] || continue; eval A=\$A$k; echo "== $GR arm $k: G2048_LEAFCUT=$A against base, $G games seed $SD"
  python3 runs/luckfit.py $D/base.out --pair $D/arm$k.out 2>&1 | tail -3; python3 -I $N/firstdiff.py $D/base.src $D/arm$k.src; done
echo "slot exit $(date +%H:%M)"
