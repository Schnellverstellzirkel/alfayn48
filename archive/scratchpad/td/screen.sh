#!/bin/bash
# screen.sh: the same learning (one pair... one set of tables for the whole game, 300,000 games, restarts from the network's boards) for several sets of shapes, each read inside the trainer at two tiles ahead on 600 games
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
for sh in lines,squares lines,squares,L lines,squares,T lines,squares,S lines,squares,L,T,S; do
  target/release/tdlines $S/td/scr_${sh//,/_}.bin 300000 21 --shapes $sh --restart 0.5 --pool /mnt/steamlibrary/g2048math/pools/trace_f94_3ply_empty.bin --report 100000 --eval 600 --ahead 2 2>&1 | grep -E "eval|300000 games" | cut -c1-230 | sed "s/^/$sh: /"
done
