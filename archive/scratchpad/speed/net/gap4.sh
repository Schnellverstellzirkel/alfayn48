#!/bin/bash
# gap4.sh END_HHMMSS: where the time of rung 3 at --cprob 0.05 goes on the flight (base 4-ply, 5-ply at 0 to 2 empty cells)
END=$1; N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; D="--plyempty 0:5,1:5,2:5 --cprob 0.05"; export LUCK=$N/luck_share5
left() { e=$(date -d "$(date +%F) ${END:0:2}:${END:2:2}:${END:4:2}" +%s); echo $(( e - $(date +%s) - 8 )); }
step() { need=$1; shift; l=$(left); if [ $l -lt $need ]; then echo "skipped ($l s left, needs $need): $*" >> $N/gap4.log; return 1; fi; return 0; }
step 60 a && PLY=4 TMO=$(( $(left) < 150 ? $(left) : 150 )) $N/deep3.sh r3_base 64 3 $D --gpuflight 256
step 60 b && G2048_GPUPROF=1 PLY=4 TMO=$(( $(left) < 150 ? $(left) : 150 )) $N/deep3.sh r3_prof 64 3 $D --gpuflight 256
step 60 c && { PLY=4 TMO=$(( $(left) < 150 ? $(left) : 150 )) $N/deep3.sh r3_perf 64 3 $D --gpuflight 256 & sleep 30; P=$(for p in $(ls /proc | grep -E '^[0-9]+$'); do [ "$(readlink /proc/$p/exe 2>/dev/null)" = "$N/luck_share5" ] && echo $p; done | head -1); [ -n "$P" ] && perf record -F 499 -g -p $P -o $N/r3.perf -- sleep 40 > /dev/null 2>&1; wait; }
step 60 d && PLY=4 TMO=$(( $(left) < 150 ? $(left) : 150 )) $N/deep3.sh r3_k512 128 3 $D --gpuflight 512
