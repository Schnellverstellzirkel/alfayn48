#!/bin/bash
# data agent 2026-11-25: the fringe of the eps-set cut (children of every eps-set move at a cut board, listed, not in the cut), then solve A probed on it
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3; cd /home/amipo/workspace/Glass-of-water/g2048
bash runs/qrun.sh data 2 3 --est 300 --value 60 -- /usr/bin/time -f "%e s %M KB" target/release/repr_fringe /mnt/steamlibrary/g2048math/blkz/uni8q $S/cut32512_eps9999.u64 $S/cut32512_epsfringe.u64 > $S/fringe.txt 2>&1
cat $S/fringe.txt; [ -s $S/cut32512_epsfringe.u64 ] || exit 1
bash runs/qrun.sh data 2 9 --est 4000 --value 60 -- bash $S/probeA_fringe.sh > $S/probeA_fringe.txt 2>&1
tail -4 $S/probeA_fringe.txt; ls -la $S/cut32512_epsfringe_A.bin
