#!/bin/bash
# gap19.sh END_HHMMSS: checks of v15 (v14 + the compact insert): runs/speed_check_gpucprob.sh, the full player (speed_check_luck.sh,
# 32 games, CPU path against the flight); then v10 (live) against v15, order v15 v10 v10 v15, rung 3 at --cprob 0.05, 64 games
END=$1; N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; D="--plyempty 0:5,1:5,2:5 --cprob 0.05"
left() { e=$(date -d "$(date +%F) ${END:0:2}:${END:2:2}:${END:4:2}" +%s); echo $(( e - $(date +%s) - 8 )); }
cd /home/amipo/workspace/Glass-of-water/g2048; B=$N/luck_v17
echo "gpucprob start $(date +%T), $(left) s left" >> $N/check24.log
timeout -s INT $(left) runs/speed_check_gpucprob.sh $B >> $N/check24.log 2>&1; echo "gpucprob exit $? at $(date +%T)" >> $N/check24.log
l=$(left)
if true; then echo "full player skipped (memory: 13 GB do not fit beside the two jobs of the networks agent)" >> $N/check24.log
else timeout -s INT $l runs/speed_check_luck.sh $B $B 32 256 gpuflight >> $N/check24.log 2>&1; echo "full player exit $? at $(date +%T)" >> $N/check24.log; fi
for v in v17 v15 v15 v17; do l=$(left); [ $l -lt 50 ] && { echo "gap19: skipped $v ($l s left)" >> $N/deep.log; continue; }
  case $v in v15) L=/home/amipo/workspace/Glass-of-water/g2048/target_speed/release/luck;; v17) L=$B;; esac
  LUCK=$L PLY=4 TMO=$(( l < 80 ? l : 80 )) $N/deep4.sh g24${v}_$RANDOM 64 3 $D --gpuflight 256
done
l=$(left); if [ $l -gt 150 ]; then timeout -s INT $(( l - 10 )) env G2048_STEPS=1 $N/vb.sh insert 5 > $N/steps24.log 2>&1; echo "steps exit $? at $(date +%T)" >> $N/steps24.log; else echo "steps skipped ($l s left)" > $N/steps24.log; fi
# v18 (G2048_GPUGRAPH=1, the chain as one CUDA graph): its card check, then v18 against v17 if time is left
l=$(left); if [ $l -gt 120 ]; then echo "gpucprob v18 graph start $(date +%T)" >> $N/check24g.log; G2048_GPUGRAPH=1 timeout -s INT $(( l - 60 )) runs/speed_check_gpucprob.sh $N/luck_v18 >> $N/check24g.log 2>&1; echo "exit $? at $(date +%T)" >> $N/check24g.log; fi
if grep -q "^ALL SAME" $N/check24g.log 2>/dev/null; then for v in v18g v17 v18g v17; do l=$(left); [ $l -lt 50 ] && continue
  case $v in v18g) LUCK=$N/luck_v18 G2048_GPUGRAPH=1 PLY=4 TMO=$(( l < 80 ? l : 80 )) $N/deep4.sh g24${v}_$RANDOM 64 3 $D --gpuflight 256;; v17) LUCK=$N/luck_v17 PLY=4 TMO=$(( l < 80 ? l : 80 )) $N/deep4.sh g24${v}_$RANDOM 64 3 $D --gpuflight 256;; esac; done; fi
# the swap the coordinator approved (2026-11-20 08:15): v17 goes live only if both checks passed and the live source is still v15
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed
if grep -q "^ALL SAME" $N/check24.log && grep -q "^SAME:" $N/check24.log && cmp -s src/fastgpu.rs $S/fastgpu_v15.rs && cmp -s kernels/fastleaf.cu $S/fastleaf_v15.cu; then
  cp $S/fastgpu_v17.rs src/.fastgpu.new && mv src/.fastgpu.new src/fastgpu.rs
  CARGO_TARGET_DIR=target_speed nice cargo build --release --offline -j 4 --bin luck > $N/swap24.log 2>&1; echo "build exit $?" >> $N/swap24.log
  echo "v17 checks ($(date +%H:%M)): runs/speed_check_gpucprob.sh ALL SAME, full player SAME on 32 games (net/check24.log). Swapped live by rename (src/fastgpu.rs = fastgpu_v17.rs: per worker at most ceil(games / workers) games); target_speed rebuilt." >> SPEED.md
  echo "- Speed agent $(date +%H:%M): flight v17 is live in src/fastgpu.rs (speed_check_gpucprob ALL SAME, full player SAME on 32 games). It only changes how games are dealt to the flight's worker threads, so runs under 256 games no longer slow down at random. Rebuild and re-pin player.conf between your runs when it suits you." >> JOURNAL.md
  echo "swapped at $(date +%T)" >> $N/swap24.log
else echo "not swapped at $(date +%T): checks $(grep -c '^ALL SAME' $N/check24.log) $(grep -c '^SAME:' $N/check24.log), live v15 $(cmp -s src/fastgpu.rs $S/fastgpu_v15.rs && echo yes || echo no)" >> $N/swap24.log; fi
