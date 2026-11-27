#!/bin/bash
# fl1024chk.sh (architecture agent, 2026-11-24 03:22): the live conf at FLIGHT 1024 with bin/luck_fol2 against the split28672 seed 1 base
# (played at FLIGHT 256): 32 games plain, and 32 games --follow base.tr:base.out:31744 with no arm (must equal the base's first 32 lines).
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_BIN=$M/bin/luck_fol2; D=$M/traces/reread/split28672_1; P=$M/pools/own/split28672.bin
head -32 $D/base.out > $N/fl_ref.out; grep -q "^FLIGHT=1024" runs/player.conf || { echo "conf is not at 1024"; exit 3; }
t0=$(date +%s); bash runs/player.sh 32 1 $N/fl_plain.out $P > /dev/null 2>&1; t1=$(date +%s)
bash runs/player.sh 32 1 $N/fl_fol.out $P --follow $D/base.tr:$D/base.out:31744 > /dev/null 2>&1; t2=$(date +%s)
for f in plain fol; do s=DIFFERENT; cmp -s $N/fl_$f.out $N/fl_ref.out && s=same; echo "$f: $(wc -l < $N/fl_$f.out) lines, $s bytes"; done
echo "plain $((t1 - t0)) s, follow $((t2 - t1)) s"; grep -h "requests to the GPU" $N/fl_plain.log | head -1 | cut -c1-160; echo "slot exit $(date +%H:%M)"
