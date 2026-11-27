#!/bin/bash
# u8x_d.sh (copy of u8x_c.sh, coordinator 15:14: the clean pair without the mask store on luck_v43b. stack5 answers uni8q's place
# from u8m_CD and guards that table 1 is uni8q, so both arms drop those two lines: control = stack5 without the store (uni8q's full
# masks), arm = the same with u8x in uni8q's place; control and arm play side by side. Waits for ring_d.sh's read. Earlier: u8x_c.sh, copy of u8x_b.sh; coordinator 12:55 and data 13:10: one solve gives u8x and data's option 3, --probe on data's pool, masks on /,
# value 59 after the ring, in-run dry start in u8x_solve.sh; earlier: copy of u8x.sh with the disk rule; Lean 2026-11-27, coordinator's post-headline candidate after the ring): uni8q re-solved with its list exits valued by real
# outcome (lean_sq/u8lin.txt: fixed tile-sum bands, out-of-sample R2 0.47 to 0.50; lin features added nothing), uni8q's flags otherwise
# (zero-value byte check: 76 of 76 files from 32832). Waits for ring_c.sh's read. Solve into SQ/u8x on / (value 59, 10 GB, 4 cores),
# only if /mnt keeps 50 GB after uni8q's 21 GB. Paired play from the 31744 domain entries of the base traces (entry31744.bin):
# stack5 against stack5 with uni8q replaced by u8x. Then pairu8x.py: paired win and calibration on the exits the arm takes.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq; L=/mnt/steamlibrary/g2048math/lean_sq; M=/mnt/steamlibrary/g2048math
T=$M/tgt_lean/release; Q="bash runs/qrun.sh math"; B=$M/blk/uni8q; cd /home/amipo/workspace/Glass-of-water/g2048
while ! grep -q "ring1 against ring0" $L/ring.log 2>/dev/null; do pgrep -f "ring_d.sh" >/dev/null || { echo "ring_d.sh ended without its read"; exit 9; }; sleep 120; done
if [ ! -f $L/U.1.done ]; then $Q 1 3 --est 300 --value 59 -- python3 $S/pi/entrybuild.py $L/u8exit2.txt $L/entry31744.bin; [ -s $L/entry31744.bin ] || exit 1; touch $L/U.1.done; fi
# u8x_b.sh: the coordinator's disk rule of 07:46. The ring read positive (paired mean above 0): keep sqX, write u8x on / (SQ/u8x).
# Otherwise: delete sqX, write u8x on /mnt (lean_sq/u8x). Either way the target disk must keep its floor (/mnt 50 GB, / 40 GB) plus 21 GB.
DP=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/opt3u/probe31744.bin
z0=-1; while true; do z=$(stat -c %s $DP 2>/dev/null || echo 0); [ "$z" -gt 0 ] && [ "$z" = "$z0" ] && break; z0=$z; sleep 60; done
if [ ! -f $L/U.2.done ]; then echo "== solve $(date +%H:%M), probe pool $(( $(stat -c %s $DP) / 8 )) boards"; U=$S/u8x; fl=40; dk=/
  free=$(df -BG --output=avail $dk | tail -1 | tr -dc 0-9); [ "$free" -ge $((fl + 21)) ] || { echo "disk $dk: ${free} GB free, needs $((fl + 21))"; exit 2; }
  echo "$U" > $L/u8x.where; $Q 4 10 --est 6000 --value 59 -- bash $S/pi/u8x_solve.sh $U $DP $L/u8x_probe31744.txt || exit 2; touch $L/U.2.done; fi
U=$(cat $L/u8x.where); if [ ! -f $L/U.3.done ]; then grep -vF -e 'player_u8cd.conf: UMASK[1] is $(basename' -e 'export G2048_MSTORE=' runs/player_stack5.conf > $L/conf_u8n.conf
  sed "s#^  \"\$M/blk/uni8q\"#  \"$U\"#" $L/conf_u8n.conf > $L/conf_u8x.conf
  [ "$(diff runs/player_stack5.conf $L/conf_u8n.conf | grep -c '^<')" = 2 ] && [ "$(diff runs/player_stack5.conf $L/conf_u8n.conf | grep -c '^>')" = 0 ] || { echo "control conf is not stack5 minus 2 lines"; exit 3; }
  [ "$(diff $L/conf_u8n.conf $L/conf_u8x.conf | grep -c '^>')" = 1 ] || { echo "arm conf diff is not one line"; exit 3; }; touch $L/U.3.done; fi
if [ ! -f $L/U.4.done ]; then echo "== control and arm $(date +%H:%M)"; rm -f $L/u8x0.* $L/u8x1.*
  $Q 4 4 --gpu 0 --est 3000 --value 59 -- bash $S/pi/u8xplay2.sh $L/conf_u8n.conf u8x0 > $L/u8x0.q 2>&1 & C=$!
  $Q 4 5 --gpu 0 --est 3000 --value 59 -- bash $S/pi/u8xplay2.sh $L/conf_u8x.conf u8x1 > $L/u8x1.q 2>&1 & A=$!
  wait $C; rc=$?; wait $A; ra=$?; tail -1 $L/u8x0.q; tail -1 $L/u8x1.q; [ $rc = 0 ] && [ $ra = 0 ] || exit 4; touch $L/U.4.done; fi
echo "== read $(date +%H:%M)"; $Q 2 4 --est 300 --value 59 -- $T/dropstat sqexit2 $U 31744 $L/u8x1_exit.txt -- $L/u8x1.tr
$Q 1 3 --est 300 --value 59 -- python3 $S/pi/pairu8x.py
