#!/bin/bash
# folchk.sh (architecture agent, 2026-11-23): luck_fol2 = shared src + scheduling's follow_anti.patch with --anti removed. CPU, 12 games of
# entry_28672 seed 7, live player.conf. (1) no flags: luck_fol2 = luck_v23 bytes. (2) --follow at LO 31744 through runs/sched/follow.sh = base bytes.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_FLIGHT=0; P=$M/pools/entry_28672.bin
PLAYER_BIN=$M/bin/luck_v23 bash runs/player.sh 12 7 $N/fc_v23.out $P > /dev/null 2>&1
PLAYER_BIN=$N/luck_fol2 bash runs/player.sh 12 7 $N/fc_fol2.out $P > /dev/null 2>&1
cmp -s $N/fc_v23.out $N/fc_fol2.out && echo "(1) no flags: same bytes as luck_v23 ($(md5sum < $N/fc_v23.out | cut -c1-10))" || echo "(1) no flags: DIFFERENT"
t0=$(date +%s); r=$(PLAYER_BIN=$N/luck_fol2 bash runs/sched/follow.sh 31744 12 7 $P $N/fc_follow.out 2>&1 | grep "follow: base"); t1=$(date +%s)
B=${r#follow: base }; cmp -s $B $N/fc_follow.out && echo "(2) --follow 31744: same bytes as its base ($B), $((t1 - t0)) s with the base run" || echo "(2) --follow: DIFFERENT ($r)"
cmp -s $B $N/fc_fol2.out && echo "(3) base with --trace --tracex = plain luck_fol2 bytes" || echo "(3) base with trace differs from plain"
