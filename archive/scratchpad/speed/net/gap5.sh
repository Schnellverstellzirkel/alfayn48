#!/bin/bash
# gap5.sh END_HHMMSS: flight v6 (insert by node and tile) on rung 3 at --cprob 0.05: same bytes, time against v5, steps with the leaf count, system calls
END=$1; N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; D="--plyempty 0:5,1:5,2:5 --cprob 0.05"
left() { e=$(date -d "$(date +%F) ${END:0:2}:${END:2:2}:${END:4:2}" +%s); echo $(( e - $(date +%s) - 8 )); }
step() { need=$1; shift; l=$(left); if [ $l -lt $need ]; then echo "skipped ($l s left, needs $need): $*" >> $N/gap5.log; return 1; fi; return 0; }
t() { l=$(left); echo $(( l < $1 ? l : $1 )); }
step 45 a && LUCK=$N/luck_v6 PLY=4 TMO=$(t 60) $N/deep3.sh v6_r3 64 3 $D --gpuflight 256
step 45 b && LUCK=$N/luck_share5 PLY=4 TMO=$(t 60) $N/deep3.sh v5_r3b 64 3 $D --gpuflight 256
step 45 c && G2048_GPUPROF=1 LUCK=$N/luck_v6 PLY=4 TMO=$(t 60) $N/deep3.sh v6_r3prof 64 3 $D --gpuflight 256
step 30 d && { LUCK=$N/luck_v6 TMO=$(t 40) $N/deep3.sh v6_deep48 48 3 --plyempty 0:5,1:5,2:5 --cprob 0.2 --gpuflight 256; LUCK=$N/luck_v6 TMO=$(t 20) $N/deep3.sh v6_base48 48 3 --gpuflight 256; }
step 45 e && LUCK="strace -f -c -o $N/v6_r3.strace $N/luck_v6" PLY=4 TMO=$(t 70) $N/deep3.sh v6_r3strace 32 3 $D --gpuflight 256
step 100 f && timeout $(left) bash /home/amipo/workspace/Glass-of-water/g2048/runs/speed_check_gpucprob.sh $N/luck_v6 > $N/v6_gpucprob.log 2>&1
step 45 g && LUCK=$N/luck_v6 PLY=4 TMO=$(t 60) $N/deep3.sh v6_r3b 64 3 $D --gpuflight 256
