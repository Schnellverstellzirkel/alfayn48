#!/bin/bash
# doom2.sh MODE XLIST PHASE...: replays from the boards K moves before the deaths (pools of mkpool.py), stopped at X + 768.
# MODE std: the table rule of the environment as given. MODE lazy: the same rule, but the bands that a game stopped
# at X + 768 can not reach are sent to table 10 in G2048_TMAP, so that --lazy loads 5 tables in place of 8 to 10.
# The bands a game reads keep their tables, so the play is the same (checked against MODE std on the p3 files).
cd /home/amipo/workspace/Glass-of-water/g2048 || exit 1
D=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/r9_early
W=/mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin
MODE=$1; XL=$2; shift 2
n() { case $1 in 16384) echo 20;; 24576) echo 49;; 28672) echo 50;; 30720) echo 86;; esac; }
one() { # TAG X K GAMES PLY [options]
  local tag=$1 X=$2 K=$3 N=$4 PLY=$5; shift 5
  local lazy="--lazy"; [ $X = 16384 ] && lazy=""
  local map=$G2048_TMAP
  if [ $MODE = lazy ]; then case $X in
    30720) map=5,5,5,6,10,10,10,10,2,3,4,6,10,10,10,10;;
    28672) map=5,5,5,10,10,10,10,10,2,3,4,10,10,10,10,10;;
    24576) map=5,5,10,10,10,10,10,10,2,3,10,10,10,10,10,10;;
  esac; fi
  local t0=$(date +%s)
  G2048_TMAP=$map target/release/luck $W 8x6 $N 11 $PLY --pool $D/rep_${X}_k$K.bin $lazy --dump $((X+768)) $D/arr_${MODE}_$tag.bin --out $D/o_${MODE}_${tag}_${X}_k$K.txt "$@" 2> $D/err_${MODE}_$tag.txt | tail -1 | cut -c1-260
  grep -h "lazy load" $D/err_${MODE}_$tag.txt | cut -c1-120
  echo "DONE $MODE $tag X $X K $K games $N wall $(( $(date +%s) - t0 )) s"
}
for ph in "$@"; do for X in $XL; do m=$(n $X)
  case $ph in
    p3)   one p3 $X 32 $((8*m)) 3 ;;
    p3k)  one p3 $X 8 $((4*m)) 3; one p3 $X 128 $((4*m)) 3 ;;
    ad)   one ad554 $X 32 $((4*m)) 3 --plyempty 0:5,1:5,2:4 ;;
    p4)   one p4 $X 32 $((2*m)) 4 ;;
    p5)   one p5 $X 32 $((m/2)) 5 ;;
  esac
done; echo "PHASE $ph END"; done
echo ALL END
