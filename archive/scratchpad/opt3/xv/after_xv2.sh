#!/bin/bash
# data agent 2026-11-27 14:40 (re-armed, coordinator 14:35): item 2 reads sqX alone as soon as the ring's probe is done (lean_sq/R.2.done);
# item 1 reads when the sq8y re-solve (xv_sq8y2.sh, after U.2.done) has exited, then the paired sq8y minus sqX read.
cd /home/amipo/workspace/Glass-of-water/g2048; X=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/xv; L=/mnt/steamlibrary/g2048math/lean_sq; D=/mnt/steamlibrary/g2048math/chain/smap
( until [ -f $L/R.2.done ] && [ -f $L/sqX_xv_probe.txt ]; do sleep 60; done
  bash runs/qrun.sh data 1 3 --est 300 --value 63 -- bash -c "echo '## sqX, 32740..32767, 28,000 games'; python3 $X/xv_read.py $X/aft_top.txt $L/sqX_xv_probe.txt" > $X/item2.txt 2>&1; cp $X/item2.txt $D/ ) &
( until grep -q "^exit" $X/xv_sq8y.log 2>/dev/null; do sleep 60; done
  grep -q "^exit 0" $X/xv_sq8y.log || exit 1
  bash runs/qrun.sh data 1 3 --est 300 --value 63 -- bash -c "python3 $X/xv_check.py $X/check_old.txt $X/xv_sq8y_vals.txt; echo '## sq8y, 32640..32767, 3,000 games'; python3 $X/xv_read.py $X/aft.txt $X/xv_sq8y_vals.txt; echo '## sq8y, 32740..32767, 28,000 games'; python3 $X/xv_read.py $X/aft_top.txt $X/xv_sq8y_vals.txt" > $X/item1.txt 2>&1
  cp $X/item1.txt $X/xv_sq8y_vals.txt $D/
  until [ -f $L/R.2.done ] && [ -f $L/sqX_xv_probe.txt ]; do sleep 60; done
  bash runs/qrun.sh data 1 3 --est 300 --value 63 -- bash -c "echo '## 32740..32767, 28,000 games: sq8y, sqX, and sq8y minus sqX'; python3 $X/xv_read.py $X/aft_top.txt $X/xv_sq8y_vals.txt $L/sqX_xv_probe.txt" > $X/item2_paired.txt 2>&1; cp $X/item2_paired.txt $D/ ) &
wait
