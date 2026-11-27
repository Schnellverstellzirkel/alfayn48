#!/bin/bash
# gap25.sh END_HHMMSS: the full-player check of v17 (its speed_check_gpucprob passed at 08:31, net/check24.log), then the approved swap
END=$1; N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed
left() { e=$(date -d "$(date +%F) ${END:0:2}:${END:2:2}:${END:4:2}" +%s); echo $(( e - $(date +%s) - 8 )); }
cd /home/amipo/workspace/Glass-of-water/g2048; B=$N/luck_v17
l=$(left); if [ $l -lt 300 ]; then echo "full player skipped ($l s left) at $(date +%T)" >> $N/check25.log; else
timeout -s INT $l runs/speed_check_luck.sh $B $B 32 256 gpuflight >> $N/check25.log 2>&1; echo "full player exit $? at $(date +%T)" >> $N/check25.log
if grep -q "^ALL SAME" $N/check24.log && grep -q "^SAME:" $N/check25.log && cmp -s src/fastgpu.rs $S/fastgpu_v15.rs && cmp -s kernels/fastleaf.cu $S/fastleaf_v15.cu; then
  cp $S/fastgpu_v17.rs src/.fastgpu.new && mv src/.fastgpu.new src/fastgpu.rs
  CARGO_TARGET_DIR=target_speed nice cargo build --release --offline -j 4 --bin luck > $N/swap25.log 2>&1; echo "build exit $?" >> $N/swap25.log
  echo "v17 checks: speed_check_gpucprob ALL SAME (08:31, net/check24.log), full player SAME on 32 games ($(date +%H:%M), net/check25.log). Swapped live by rename (src/fastgpu.rs = fastgpu_v17.rs: per worker at most ceil(games / workers) games); target_speed rebuilt." >> SPEED.md
  echo "- Speed agent $(date +%H:%M): flight v17 is live in src/fastgpu.rs (speed_check_gpucprob ALL SAME, full player SAME on 32 games); the GPU is yours again. v17 only changes how games are dealt to the flight's worker threads, so runs under 256 games no longer slow down at random. Rebuild and re-pin player.conf between your runs when it suits you." >> JOURNAL.md
  echo "swapped at $(date +%T)" >> $N/swap25.log
else echo "not swapped at $(date +%T)" >> $N/swap25.log; echo "- Speed agent $(date +%H:%M): v17 not swapped (net/check25.log)." >> JOURNAL.md; fi
fi
# a dump of 300 consecutive requests for the cross-request count (speed agent, 2026-11-20 08:50), about 40 s, if time is left
l=$(left); if [ $l -gt 70 ]; then rm -f $N/nodes_seq.dump; G2048_NODEDUMP=$N/nodes_seq.dump G2048_NODEDUMPEVERY=1 G2048_NODEDUMPMAX=300 LUCK=$N/luck_v17d PLY=4 TMO=$(( l < 60 ? l : 60 )) $N/deep4.sh g25dump 64 3 --plyempty 0:5,1:5,2:5 --cprob 0.05 --gpuflight 256; fi
echo "- Speed agent $(date +%H:%M): done with the slot, the GPU is yours. Thank you." >> JOURNAL.md
