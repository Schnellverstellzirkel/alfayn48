#!/bin/bash
# runs/speed_check_gpucprob.sh NEW [GAMES] [K]: the pruned search (--cprob) with the games in flight on the GPU against
# the same binary on the CPU (speed agent, 2026-11-18). NEW = luck built with runs/speed_apply_cprobkey.py applied to
# src/search.rs and the src/fastgpu.rs of 2026-11-18. Every pair of --out files must be the same bytes.
# The plain test of luck on late boards (lazy network, about 9 GB, GPU 6800 MiB):
#   runs/qrun.sh speed 2 10 --gpu 6800 -- runs/speed_check_gpucprob.sh target/release/luck
NEW=$1; G=${2:-48}; K=${3:-64}; M=/mnt/steamlibrary/g2048math; T=$(mktemp -d); bad=0
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 G2048_HUGE=0
L="flock -s /home/amipo/workspace/evolutionSimulator/target/gpu.lock"
pair() { name=$1; ply=$2; shift 2; A="$M/nets/j11_ema_f94.bin 8x6 $G 3 $ply --pool $M/pools/f94_3ply_31744.bin --lazy"
  t0=$(date +%s.%N); RAYON_NUM_THREADS=2 $NEW $A --out $T/c.out "$@" > $T/c.log 2>&1; t1=$(date +%s.%N)
  RAYON_NUM_THREADS=2 $L $NEW $A --out $T/g.out "$@" --gpuflight $K > $T/g.log 2>&1; t2=$(date +%s.%N)
  req=$(grep -o "gpuflight: [0-9]* requests" $T/g.log | grep -o "[0-9]*")
  if [ -s $T/c.out ] && cmp -s $T/c.out $T/g.out && [ "${req:-0}" -gt 0 ]; then echo "same   $name: CPU $(echo "$t1 - $t0" | bc | cut -c1-6) s, GPU $(echo "$t2 - $t1" | bc | cut -c1-6) s, $req requests to the GPU"
  else echo "DIFF   $name (requests to the GPU: ${req:-none})"; tail -2 $T/g.log | cut -c1-200; bad=1; fi; }
pair "5-ply at 0 or 1 empty cells, --cprob 0.2" 3 --plyempty 0:5,1:5 --cprob 0.2
pair "4-ply, --cprob 0.2" 4 --cprob 0.2
pair "5-ply at 0 to 2 empty cells, --cprob 0.05" 3 --plyempty 0:5,1:5,2:5 --cprob 0.05
pair "6-ply at 0 empty cells, --cprob 0.3" 3 --plyempty 0:6 --cprob 0.3
pair "no --cprob, 5-ply at 0 or 1 empty cells" 3 --plyempty 0:5,1:5
rm -rf "$T"; [ $bad = 0 ] && echo "ALL SAME" || echo "DIFFERENT"
