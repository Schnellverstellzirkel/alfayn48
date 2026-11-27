#!/bin/bash
# mallrun.sh (architecture agent, 2026-11-24, scheduling: re-read clients grow to 4.4 to 4.6 GB in 1 to 2 h): scheduling's
# re-read client command (sched/mem/cmd.txt, env.sh), 2,000 games in place of 300, on N/luck_mall (luck_trim + G2048_MALLSTAT,
# measurement only) with a mallinfo2 line every 30 s. Bytes: the first 300 games against sched/mem/A_base.out.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net
D=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sched/mem
cd /home/amipo/workspace/Glass-of-water/g2048; . $D/env.sh; export G2048_MALLSTAT=30
CMD=$(cat $D/cmd.txt); CMD=${CMD/OUTFILE/$N/mall.out}; CMD=${CMD/\/mnt\/steamlibrary\/g2048math\/bin\/luck_fol2/$N/luck_mall}; CMD=${CMD/ 300 1 4 / 2000 1 4 }
echo "$CMD" | cut -c1-200
t0=$(date +%s); bash -c "exec $CMD" > $N/mall.log 2>&1; echo "exit $? wall $(( $(date +%s) - t0 )) s"
head -300 $N/mall.out | cmp -s - $D/A_base.out && echo "first 300 games: same bytes as A_base" || echo "first 300 games: DIFFERENT from A_base"
grep mallstat $N/mall.log | awk 'NR % 4 == 1'
