#!/bin/bash
# Fitted value iteration with a frozen teacher (kernels/td.cu FVI, MATH.md Lemmas 72 to 74).
# The student starts as a copy of the teacher. On every late-stage board it visits, every legal afterstate a gets
# V_student(a) <- B1_teacher(a). The log's last column counts the boards where the student's 1-ply move is not the
# teacher's 2-ply move.
# Usage: fvi.sh NAME TEACHER RATE_PER_WEIGHT SECONDS SNAPS GAMES [VAR=VALUE ...]
cd /home/amipo/workspace/Glass-of-water/g2048
L=/home/amipo/workspace/evolutionSimulator/target/gpu.lock
NAME=$1; TEACHER=$2; RATE=$3; SECS=$4; SNAPS=$5; GAMES=$6; shift 6
[ -f weights/$NAME.bin ] || cp $TEACHER weights/$NAME.bin
env G2048_RESTART=0.9 G2048_RESTART2=1.0 G2048_WARMUP=120 "$@" G2048_FVI=$TEACHER G2048_NET=8x6 G2048_STAGES=2 G2048_ALPHA2=$RATE G2048_SNAP=$SNAPS \
  flock -s $L target/release/train_gpu $NAME $SECS $GAMES 0.000000000001 >> runs/$NAME.log 2>&1
