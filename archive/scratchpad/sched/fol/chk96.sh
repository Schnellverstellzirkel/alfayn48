#!/bin/bash
# follow-mode byte check (scheduling agent 2026-11-23): A = live player, B = A + one ply more from tile sum 31744.
# B full against B --follow A's trace under 31744: the .out files must be the same bytes. Times give the multiplier.
D=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sched/fol/r96
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_BIN=/mnt/steamlibrary/g2048math/tgt_sched/luck_fol PLAYER_FLIGHT=0
P=/mnt/steamlibrary/g2048math/pools/entry_28672.bin; G=${1:-24}; S=${2:-901}; X="--plysum 31744:1099511627776:1"
t() { local t0=$(date +%s.%N); "$@" > /dev/null 2>&1; echo "$(echo "$(date +%s.%N) - $t0" | bc)"; }
ta=$(t bash runs/player.sh $G $S $D/A.out $P --trace $D/A.tr --tracex)
tb=$(t bash runs/player.sh $G $S $D/B.out $P $X)
tf=$(t bash runs/player.sh $G $S $D/F.out $P $X --follow $D/A.tr:$D/A.out:31744)
echo "A $ta s | B full $tb s | B follow $tf s"; cmp $D/B.out $D/F.out && echo "B full and B follow: same bytes"
grep -h "follow" $D/F.log; for f in A B F; do tail -1 $D/$f.log | cut -c1-200; done
tz=$(t bash runs/player.sh 0 $S $D/Z.out $P); echo "startup (0 games) $tz s"
tn=$(t bash runs/player.sh $G $S $D/N.out $P --anti); echo "A with --anti $tn s"; tail -1 $D/N.log | cut -c1-200
