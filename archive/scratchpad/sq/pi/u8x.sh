#!/bin/bash
# u8x.sh (Lean 2026-11-27, coordinator's post-headline candidate after the ring): uni8q re-solved with its list exits valued by real
# outcome (lean_sq/u8lin.txt: fixed tile-sum bands, out-of-sample R2 0.47 to 0.50; lin features added nothing), uni8q's flags otherwise
# (zero-value byte check: 76 of 76 files from 32832). Waits for ring_b.sh to end. Solve into lean_sq/u8x (value 60, 10 GB, 4 cores),
# only if /mnt keeps 50 GB after uni8q's 21 GB. Paired play from the 31744 domain entries of the base traces (entry31744.bin):
# stack5 against stack5 with uni8q replaced by u8x. Then pairu8x.py: paired win and calibration on the exits the arm takes.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq; L=/mnt/steamlibrary/g2048math/lean_sq; M=/mnt/steamlibrary/g2048math
T=$M/tgt_lean/release; Q="bash runs/qrun.sh math"; B=$M/blk/uni8q; cd /home/amipo/workspace/Glass-of-water/g2048
while ! grep -q "ring1 against ring0" $L/ring.log 2>/dev/null; do pgrep -f "ring_b.sh" >/dev/null || { echo "ring_b.sh ended without its read"; exit 9; }; sleep 120; done
if [ ! -f $L/U.1.done ]; then $Q 1 3 --est 300 --value 61 -- python3 $S/pi/entrybuild.py $L/u8exit2.txt $L/entry31744.bin; [ -s $L/entry31744.bin ] || exit 1; touch $L/U.1.done; fi
if [ ! -f $L/U.2.done ]; then echo "== solve $(date +%H:%M)"; free=$(df -BG --output=avail /mnt/steamlibrary | tail -1 | tr -dc 0-9); [ "$free" -ge 72 ] || { echo "disk: ${free} GB free, needs 72"; exit 2; }
  rm -rf $L/u8x; $Q 4 10 --est 6000 --value 60 -- /usr/bin/time -f "%e s %M KB" $T/blkud 8 $B/arr.bin --arrin $B/arr.bin --smin 31744 --target 15 --scap 32848 --dup 10 --hcap 160 \
    --u16 --outv 0 --eps 0.0002 --exitval lin:$L/u8lin.txt --maskout $L/u8x 2>&1 | grep -E "^G = |mask table| s [0-9]+ KB|rror|panic" || exit 2; touch $L/U.2.done; fi
if [ ! -f $L/U.3.done ]; then sed "s#^  \"\$M/blk/uni8q\"#  \"$L/u8x\"#" runs/player_stack5.conf > $L/conf_u8x.conf
  [ "$(diff runs/player_stack5.conf $L/conf_u8x.conf | grep -c '^>')" = 1 ] || { echo "conf diff is not one line"; exit 3; }; touch $L/U.3.done; fi
if [ ! -f $L/U.4.done ]; then echo "== control $(date +%H:%M)"; $Q 4 4 --gpu 0 --est 3000 --value 61 -- bash $S/pi/u8xplay.sh runs/player_stack5.conf u8x0 || exit 4; touch $L/U.4.done; fi
if [ ! -f $L/U.5.done ]; then echo "== arm $(date +%H:%M)"; $Q 4 5 --gpu 0 --est 3000 --value 61 -- bash $S/pi/u8xplay.sh $L/conf_u8x.conf u8x1 || exit 5; touch $L/U.5.done; fi
echo "== read $(date +%H:%M)"; $Q 2 4 --est 300 --value 61 -- $T/dropstat sqexit2 $L/u8x 31744 $L/u8x1_exit.txt -- $L/u8x1.tr
$Q 1 3 --est 300 --value 61 -- python3 $S/pi/pairu8x.py
