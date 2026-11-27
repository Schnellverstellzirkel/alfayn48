#!/bin/bash
# round_d.sh K (Lean 2026-11-27 04:50, copy of round_c.sh: step 1 solves with --exitval lin:PI/lin$K.txt when it exists; the solve declares
# 4 GB and the hybrid play 4 GB (measured 2.4 and 3.1 GB); step 6 adds oos.py (the lin fit for the next round) and calib.py (the
# model against the outcome on taken exits, the paired result against the control live0, the exits taken at 30592-30719))
# round_c.sh K (Lean 2026-11-27 03:22, copy of round_b.sh: the play-outs declare 3.5 GB, PMEM; the hybrid play kept 7 GB. Measured: the
# hybrid play of 11,333 games peaked at VmHWM 3.1 GB, RssAnon 1.8 GB, the rest file pages of the mapped network and tables)
# round_b.sh K (Lean 2026-11-27, copy of round.sh; 01:50: plays on the CPU path when CPU=1, the default, because the card is full)
# round.sh K (Lean 2026-11-27): round K of the policy iteration on st11k's exit values at 30720 and up (coordinator 01:05). Bands: PI/bands$K.txt.
# (1) top solve: st11k from 30592, --exitval sums1:bands$K, away 0.32, into PI/top$K; (2) PI/hyb$K = live st11k below 30592 and top$K from
# 30592 on (dropstat splice), with dropstat exitset at 30592 to 31232; (3) the stack4n player with table 2 = hyb$K plays the 11,333 entry boards
# (PI/entry30528.bin) to the first new 2048 (--stopmore 11) or death, traced (--tracex); (4) dropstat trace2: every legal move of every
# advised board at 30720 to 31232 in those games; (5) pool: up to 400 list exits (class 1) a 64-band, one new tile each (bandcal's draw),
# played out by the live player (player_f256.conf, luck_v41c, as the st11k pool) to the first new 2048 or death, traced for the end board;
# (6) codes 0 death, 1 home (the end board fits bcde), 2 away; refit 30720-30783 and 30784-31232 into PI/bands$((K+1)).txt.
K=$1; S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq; PI=/mnt/steamlibrary/g2048math/lean_pi
T=/mnt/steamlibrary/g2048math/tgt_lean/release; M=/mnt/steamlibrary/g2048math; B=$M/blk; LB=${LB:-/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/adv/luck_v41c}; Q="bash runs/qrun.sh math"
CPU=${CPU:-1}
# play route: the card (a shared f94 client, value 64) or the CPU path (PLAYER_FLIGHT=0, the same bytes: architecture chk41, 250 of 250)
play() { local E=$1 R=$2; shift 2; if [ "$CPU" = 1 ]; then $Q 4 $R --gpu 0 --est $E --value 64 -- env -u G2048_GPUW -u G2048_GPUCHUNK -u G2048_GPUWAIT PLAYER_FLIGHT=0 "$@"
  else $Q 2 6 --gpu 900 --gshared f94:5800 --shared f94:6 --est $E --value 64 -- env "$@"; fi; }
A="--target 11 --scap 31232 --dup 7 --hcap 80 --homew bcde --homed acde --away 0.32"; cd /home/amipo/workspace/Glass-of-water/g2048
step() { [ -n "$UPTO" ] && [ $1 -gt $UPTO ] && { echo "stop before step $1 (UPTO=$UPTO)"; exit 0; }; [ -f $PI/r$K.$1.done ] && return 1; echo "== round $K step $1 $(date +%H:%M)"; return 0; }
EXV=sums1:$PI/bands$K.txt; [ -f $PI/lin$K.txt ] && EXV=lin:$PI/lin$K.txt
if step 1; then echo "exit values: $EXV"; $Q 4 4 --est 1500 --value 65 -- /usr/bin/time -f "%e s %M KB" $T/blkud 6 $B/st11k/arr.bin --arrin $B/st11k/arr.bin --smin 30592 $A --u16 --outv 0 \
    --exitval $EXV --eps 0.0002 --maskout $PI/top$K 2>&1 | grep -E "^G = |^exit values| s [0-9]+ KB|rror|panic|states solved|mask table" || exit 1
  du -sh $PI/top$K; touch $PI/r$K.1.done; fi
if step 2; then rm -rf $PI/hyb$K; $T/dropstat splice $B/st11k $PI/top$K $PI/hyb$K 30592 || exit 2
  $Q 4 3 --est 300 --value 65 -- $T/dropstat exitset $PI/hyb$K 30592 31232 | tee $PI/exitset$K.txt; touch $PI/r$K.2.done; fi
if step 3; then sed "s#\"\$M/blk/st11k\"#\"$PI/hyb$K\"#" runs/player_stack4n.conf > $PI/conf_hyb$K.conf; grep -c "$PI/hyb$K" $PI/conf_hyb$K.conf | grep -q 1 || { echo "conf: table 2 not swapped"; exit 3; }
  N=$(( $(stat -c %s $PI/entry30528.bin) / 8 ))
  play 3600 4 PLAYER_CONF=$PI/conf_hyb$K.conf PLAYER_BIN=$LB bash runs/player.sh $N 1127 $PI/play$K.out $PI/entry30528.bin --stopmore 11 --trace $PI/play$K.tr --tracex | tail -2
  [ -s $PI/play$K.tr ] || exit 3; touch $PI/r$K.3.done; fi
if step 4; then $Q 4 4 --est 300 --value 65 -- $T/dropstat trace2 $PI/hyb$K $PI/rec$K.rec 30720 31233 -- $PI/play$K.tr || exit 4; touch $PI/r$K.4.done; fi
if step 5; then python3 - $PI $K <<'PY' || exit 5
import sys, numpy as np
PI, K = sys.argv[1], sys.argv[2]
dt = np.dtype([("y", "<u8"), ("g", "<u4"), ("v", "<f4"), ("c", "u1"), ("pl", "u1"), ("w", "u1"), ("d", "u1"), ("s", "<u4")])
r = np.fromfile(f"{PI}/rec{K}.rec", dtype=dt); print(f"round {K}: {len(r)} records, classes {np.bincount(r['c'], minlength=4).tolist()}, {len(np.unique(r['g']))} games")
x = r[r["c"] == 1]; s = x["s"].astype(np.int64); rng = np.random.default_rng(1127012 + int(K))
for lo in range(30720, 31233, 64):
    k = np.flatnonzero((s >= lo) & (s < lo + 64))
    if len(k): print(f"band {lo}: {len(k)} exit occurrences in {len(np.unique(x['g'][k]))} games, {int(x['pl'][k].sum())} played")
print(f"all: {len(x)} exit occurrences, {int(x['pl'].sum())} played; at 30784 and up {int((s >= 30784).sum())} ({(s >= 30784).mean():.3f})")
# coordinator 01:20: bands cut by exit count (about 400 each), so the draw is uniform over the occurrences (no cap per fixed band)
idx = rng.choice(len(x), min(1600, len(x)), replace=False).tolist(); print(f"drawn {len(idx)} uniformly over the occurrences")
boards = []
for i in idx:
    y = int(x["y"][i]); e = [c for c in range(16) if (y >> (4 * c)) & 15 == 0]; c = e[rng.integers(len(e))]; boards.append(y | ((1 if rng.random() < 0.9 else 2) << (4 * c)))
np.array(boards, dtype="<u8").tofile(f"{PI}/pool{K}.bin"); x["y"][np.array(idx, dtype=int)].tofile(f"{PI}/pool{K}.bin.y"); x["pl"][np.array(idx, dtype=int)].tofile(f"{PI}/pool{K}.pl")
print(f"pool {PI}/pool{K}.bin: {len(boards)} boards")
PY
  N=$(( $(stat -c %s $PI/pool$K.bin) / 8 ))
  play 1800 ${PMEM:-3.5} PLAYER_CONF=$S/../speed/adv/player_f256.conf PLAYER_BIN=$S/../speed/adv/luck_v41c bash runs/player.sh $N 20261130 $PI/pool$K.out $PI/pool$K.bin --stopmore 11 --trace $PI/pool$K.tr --tracex | tail -2
  [ -s $PI/pool$K.out ] || exit 5; touch $PI/r$K.5.done; fi
if step 6; then python3 $S/pi/refit.py $PI $K || exit 6; python3 $S/pi/oos.py $PI $K 2>&1 | grep -v "Warning\|ret = \|print(" || exit 6
  $Q 4 3 --est 120 --value 65 -- $T/dropstat trace2 $PI/hyb$K $PI/rec${K}lo.rec 30592 30720 -- $PI/play$K.tr | tail -1; python3 $S/pi/calib.py $PI $K || exit 6; touch $PI/r$K.6.done; fi
echo "round $K done $(date +%H:%M)"
