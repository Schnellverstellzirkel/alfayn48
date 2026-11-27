#!/bin/bash
# ring_d.sh (copy of ring_c.sh: stack5 answers table 1 (uni8q's place) from the mask store u8m_CD and guards that UMASK[1] is uni8q;
# with sqX inserted first, the arm conf moves the store index and the guard to table 2; ring_c.sh's arm stopped on the guard. Earlier: ring_c.sh, copy of ring_b.sh, coordinator's memory order of 10:31: the solve streams its layers with the mapped --stream on / and is
# declared at 12.5 GB after the dry start (ring_dry2.sh: anon peak 11,545 MB, file 3,298 MB, to 32812); data's 2-against-4 pool probed in the same solve into lean_sq/sqX_xv_probe.txt;
# earlier: ring.sh, Lean 2026-11-27, coordinator's (b), approved for after the headline): sq8y's top from 32740 with the targeted ring (sq8y's
# 5,271 arrangements plus the 501 that real list-exit moves reach at 32740+, lean_sq/arrX_all.bin), sq8y's flags, into lean_sq/sqX
# (value 60, 20 GB: it starts once the headline's clients are gone). The arm asks sqX before sq8y (stack5.conf plus one line); the
# control is stack5.conf unchanged. Both play the 50,948 domain entries at 32640+ of the base traces (lean_sq/entry32640.bin) to the
# 32768, seed 1127, luck_v41c on the CPU path, traced. Then pairring.py. Steps are marked done in lean_sq/R.N.done.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq; L=/mnt/steamlibrary/g2048math/lean_sq; M=/mnt/steamlibrary/g2048math
T=$M/tgt_lean/release; Q="bash runs/qrun.sh math"; LB=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/adv/luck_v41c
XV=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/xv/probe_xv.bin
cd /home/amipo/workspace/Glass-of-water/g2048; N=$(( $(stat -c %s $L/entry32640.bin) / 8 ))
# play: SQ/pi/ringplay.sh CONF NAME (ring_b.sh: a shell function does not pass through qrun)
if [ ! -f $L/R.1.done ]; then echo "== control $(date +%H:%M)"; 
  $Q 4 4 --gpu 0 --est 900 --value 62 -- bash /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq/pi/ringplay.sh runs/player_stack5.conf ring0 || exit 1; [ "$(wc -l < $L/ring0.out)" = "$N" ] || exit 1; touch $L/R.1.done; fi
if [ ! -f $L/R.2.done ]; then echo "== solve $(date +%H:%M)"; rm -rf $L/sqX
  rm -rf $S/strm_ring; $Q 4 12.5 --est 4000 --value 60 -- /usr/bin/time -f "%e s %M KB" $T/blkud 8 $L/arrX_all.bin --arrin $L/arrX_all.bin --smin 32740 --target 15 --scap 32848 --dup 10 --hcap 160 \
    --u16 --outv 0 --eps 0.0002 --maskout $L/sqX --stream $S/strm_ring --probe $XV $L/sqX_xv_probe.txt 2>&1 | grep -E "^G = |mask table| s [0-9]+ KB|rror|panic" || exit 2; rm -rf $S/strm_ring; touch $L/R.2.done; fi
if [ ! -f $L/R.3.done ]; then sed -e "s#^  \"\$M/blk/sq8y\"#  \"$L/sqX\"         \# Lean 2026-11-27: targeted ring from 32740 (arrX_all)\n  \"\$M/blk/sq8y\"#" \
    -e 's/UMASK\[1\]/UMASK[2]/g' -e 's#u8m_CD.cs:1$#u8m_CD.cs:2#' runs/player_stack5.conf > $L/conf_ring.conf
  [ "$(diff runs/player_stack5.conf $L/conf_ring.conf | grep -c '^>')" = 3 ] && [ "$(diff runs/player_stack5.conf $L/conf_ring.conf | grep -c '^<')" = 2 ] || { echo "conf diff is not 1 added and 2 changed lines"; exit 3; }; touch $L/R.3.done; fi
# coordinator 15:14: both arms on luck_v43b (ringplay2.sh); the control is replayed as ring0b beside the arm, and the read pairs ring0b
# with ring1 (pairring2.py); ring0b against the 07:40 control ring0 (luck_v41c) is compared byte for byte.
if [ ! -f $L/R.4.done ]; then echo "== control on v43b and arm $(date +%H:%M)"; rm -f $L/ring0b.* $L/ring1.*
  $Q 4 4 --gpu 0 --est 1800 --value 62 -- bash $S/pi/ringplay2.sh runs/player_stack5.conf ring0b > $L/ring0b.q 2>&1 & C=$!
  $Q 4 5 --gpu 0 --est 1800 --value 62 -- bash $S/pi/ringplay2.sh $L/conf_ring.conf ring1 > $L/ring1.q 2>&1 & A=$!
  wait $C; rc=$?; wait $A; ra=$?; tail -1 $L/ring0b.q; tail -1 $L/ring1.q; [ $rc = 0 ] && [ $ra = 0 ] || exit 4
  [ "$(wc -l < $L/ring0b.out)" = "$N" ] && [ "$(wc -l < $L/ring1.out)" = "$N" ] || exit 4; touch $L/R.4.done; fi
cmp -s $L/ring0.out $L/ring0b.out && echo "ring0b.out (v43b) equals ring0.out (v41c)" || echo "ring0b.out (v43b) differs from ring0.out (v41c)"
echo "== read $(date +%H:%M)"; $Q 1 3 --est 300 --value 62 -- python3 $S/pi/pairring2.py
