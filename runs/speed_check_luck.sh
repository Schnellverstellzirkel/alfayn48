#!/bin/bash
# runs/speed_check_luck.sh REF NEW [GAMES] [K] [VARIANT...]: the full player of runs/player.conf with the binary REF (luck
# before the speed scripts) and with the binary NEW (luck after runs/speed_apply_gpuflight.py and/or
# runs/speed_apply_fold.py), on the same GAMES games (default 256) from pools/leaf_f94_16384.bin, seed 31, with the
# options of the networks agent's overnight test (--luck2 weights/x19x.bin --plyempty 0:4,1:4).
# VARIANT: gpuflight (NEW with --gpuflight K, the default), fold (NEW with --fold), foldgpu (both), plain (NEW with no
# new option). Every --out file must be the same bytes as REF's. Prints the time of each run.
# Run it through the planner with the GPU declared, for example:
#   runs/qrun.sh net 4 22 --gpu 6800 -- runs/speed_check_luck.sh target/release/luck_before target/release/luck 256 256 gpuflight fold foldgpu
# Every run sets PLAYER_FLIGHT=0 (since 2026-11-20 00:55 player.conf plays on the GPU flight by default): the CPU
# reference stays on the CPU and a variant uses the flight only through its own --gpuflight K.
# (speed agent, 2026-11-17, SPEED.md "Ready to merge" items 5 and 6)
cd /home/amipo/workspace/Glass-of-water/g2048 || exit 1
REF=$1; NEW=$2; G=${3:-256}; K=${4:-256}; shift 4 2>/dev/null; V="${*:-gpuflight}"; M=/mnt/steamlibrary/g2048math; T=$(mktemp -d)
OPT="--luck2 weights/x19x.bin --plyempty 0:4,1:4"; bad=0
run() { tag=$1; bin=$2; shift 2
  PLAYER_FLIGHT=0 PLAYER_BIN=$bin /usr/bin/time -f "$tag: %e s wall, %U s user, %S s sys" bash runs/player.sh $G 31 $T/$tag.out $M/pools/leaf_f94_16384.bin $OPT "$@" 2>&1 | grep -E "^luck \| /|^luck \| --gpuflight|luck-adjusted|^$tag:|player: luck failed|panicked" | sed 's/^luck | \/[^|]*| ply/luck | ply/' | cut -c1-260; }
run cpu $REF
for v in $V; do case $v in gpuflight) run $v $NEW --gpuflight $K;; fold) run $v $NEW --fold;; foldgpu) run $v $NEW --fold --gpuflight $K;; plain) run $v $NEW;; *) echo "unknown variant $v"; bad=1;; esac
  if cmp -s $T/cpu.out $T/$v.out; then echo "SAME: $v gives the same --out bytes as the CPU player ($(wc -l < $T/cpu.out) games, options: $OPT)"; else echo "DIFFERENT: $v ($T/cpu.out, $T/$v.out)"; bad=1; fi; done
[ $bad = 0 ] && rm -rf $T; exit $bad
