#!/bin/bash
# gap3.sh END_HHMMSS: version 5 of the flight in an announced GPU gap; every step is skipped or cut when the gap would end
END=$1; N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; D="--plyempty 0:5,1:5,2:5 --cprob 0.2"; export LUCK=$N/luck_v5
left() { e=$(date -d "$(date +%F) ${END:0:2}:${END:2:2}:${END:4:2}" +%s); echo $(( e - $(date +%s) - 8 )); }
step() { need=$1; shift; l=$(left); if [ $l -lt $need ]; then echo "skipped ($l s left, needs $need): $*" >> $N/gap3.log; return 1; fi; return 0; }
( while true; do echo "$(date +%H:%M:%S) $(nvidia-smi --query-gpu=memory.used --format=csv,noheader,nounits)" >> $N/gap3.gpumem; sleep 3; done ) & W=$!
step 30 a && { $N/deep3.sh v5_deep48 48 3 $D --gpuflight 256; $N/deep3.sh v5_base48 48 3 --gpuflight 256; }
step 50 b1 && $N/deep3.sh v5_deep 256 3 $D --gpuflight 256
step 50 b2 && LUCK=$N/luck_v4 $N/deep3.sh v4b_deep 256 3 $D --gpuflight 256
step 50 b3 && G2048_GPUPROF=1 $N/deep3.sh v5prof_deep 256 3 $D --gpuflight 256
step 70 c && { G2048_GPUCHUNK=2000 $N/deep3.sh v5_chunk48 48 3 $D --gpuflight 256; G2048_GPUCHUNK=2000 G2048_GPUORDER=1 $N/deep3.sh v5_chunk48_o1 48 3 $D --gpuflight 256; G2048_GPUCHUNK=2000 G2048_GPUORDER=0 $N/deep3.sh v5_chunk48_o0 48 3 $D --gpuflight 256; }
cd /home/amipo/workspace/Glass-of-water/g2048
step 60 e && { PLAYER_BIN=$N/luck_v5 /usr/bin/time -f "flight: %e s wall, %U s user" bash runs/player.sh 64 31 $N/full_gpu5.out /mnt/steamlibrary/g2048math/pools/leaf_f94_16384.bin --luck2 weights/x19x.bin --plyempty 0:4,1:4 --gpuflight 256 > $N/full_gpu5.log 2>&1; }
step 90 d && timeout $(left) bash runs/speed_check_gpucprob.sh $N/luck_v5 > $N/v5_gpucprob.log 2>&1
l=$(left); step 40 f && PLY=4 TMO=$(( l > 110 ? 110 : l )) $N/deep3.sh v5_rung4 128 3 $D --gpuflight 128
l=$(left); step 30 g && TMO=$(( l > 70 ? 70 : l )) $N/deep3.sh v5_k1024 1024 3 $D --gpuflight 1024
l=$(left); step 30 h && PLY=4 TMO=$l $N/deep3.sh v5_rung4_k512 512 3 $D --gpuflight 512
kill $W
