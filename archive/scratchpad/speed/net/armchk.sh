#!/bin/bash
# armchk.sh (architecture agent, 2026-11-24): luck --arms against separate runs, byte for byte. N/luck_arms, live runs/player.conf
# (FLIGHT 1024), base split28672 seed 1 (catalog, played by luck_fol), 24 games. Six arms, each with its own drops and LO.
# (1) without --arms: 24 plain games must equal the base's first 24 lines. (2) each arm alone (PLAYER_DROP, --follow T:B:LO).
# (3) the six arms in one process (--arms): ARMS.NAME.out must equal (2), and ARMS.out the six blocks in order.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_BIN=$N/luck_arms; D=$M/traces/reread/split28672_1; P=$M/pools/own/split28672.bin; G=24
F="$D/base.tr:$D/base.out"; head -$G $D/base.out > $N/ac_ref.out
ARMS="base:31744:- nosq:31744:sq8y noenv:30720:env nofr:28672:frames notbx:28672:tbx norel:24576:rel_st11j nost13:0:st13c,env"
t0=$(date +%s); bash runs/player.sh $G 1 $N/ac_plain.out $P > /dev/null 2>&1; s=DIFFERENT; cmp -s $N/ac_plain.out $N/ac_ref.out && s=same
echo "plain without --arms: $(wc -l < $N/ac_plain.out) lines, $s bytes as the base ($(( $(date +%s) - t0 )) s)"
t1=$(date +%s); for x in $ARMS; do IFS=: read nm lo ds <<< "$x"; dr=${ds//,/ }; [ "$dr" = - ] && dr=""
  if [ $lo = 0 ]; then PLAYER_DROP="$dr" bash runs/player.sh $G 1 $N/ac_sep_$nm.out $P > /dev/null 2>&1
  else PLAYER_DROP="$dr" bash runs/player.sh $G 1 $N/ac_sep_$nm.out $P --follow $F:$lo > /dev/null 2>&1; fi; done; t2=$(date +%s)
AA=""; for x in $ARMS; do AA="$AA --arms $x"; done
bash runs/player.sh $G 1 $N/ac_arms.out $P --follow $F:31744 $AA > /dev/null 2>&1; t3=$(date +%s)
echo "separate runs: $((t2 - t1)) s for $(echo $ARMS | wc -w) arms; one process: $((t3 - t2)) s"
: > $N/ac_cat.out; for x in $ARMS; do nm=${x%%:*}; s=DIFFERENT; cmp -s $N/ac_arms.$nm.out $N/ac_sep_$nm.out && s=same; cat $N/ac_sep_$nm.out >> $N/ac_cat.out
  echo " arm $nm ($x): $(wc -l < $N/ac_arms.$nm.out 2>/dev/null) lines, $s bytes as its own run; separate run $(wc -l < $N/ac_sep_$nm.out) lines, $(cmp -s $N/ac_sep_$nm.out $N/ac_ref.out && echo "= base" || echo "differs from base")"; done
s=DIFFERENT; cmp -s $N/ac_arms.out $N/ac_cat.out && s=same; echo "ARMS.out: $(wc -l < $N/ac_arms.out) lines, $s bytes as the six separate runs in order"
grep -h "^--arms\|panicked" $N/ac_arms.log | head -10 | cut -c1-200; grep -h "requests to the GPU" $N/ac_arms.log | head -1 | cut -c1-160
echo "slot exit $(date +%H:%M)"
