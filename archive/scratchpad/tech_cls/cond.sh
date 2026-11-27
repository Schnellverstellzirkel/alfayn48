#!/bin/bash
# techniques agent A, 2026-11-21: one conditional paired test (same binary and seed in both arms). Usage: cond.sh NAME POOL FIRST COUNT EMIN EMAX SEED "BASE ARGS" "ARM ARGS"
# Entries of POOL from index FIRST whose empty-cell count is in [EMIN, EMAX], the first COUNT of them.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; D=$S/tech_cls; N=$1
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_FLIGHT=0 PLAYER_BIN=$S/tech_luck_cls
python3 -c "
import struct; d=open('$2','rb').read(); v=struct.unpack(f'<{len(d)//8}Q', d)[$3:]
e=lambda b: sum(1 for i in range(16) if (b>>(4*i))&15==0)
s=[b for b in v if $5 <= e(b) <= $6][:$4]; open('$D/${N}_pool.bin','wb').write(b''.join(struct.pack('<Q',b) for b in s)); print(len(s))" > $D/${N}_n.txt
K=$(cat $D/${N}_n.txt)
runs/player.sh $K $7 $D/${N}_base.out $D/${N}_pool.bin $8 > $D/${N}_base.txt 2>&1
runs/player.sh $K $7 $D/${N}_arm.out $D/${N}_pool.bin $8 $9 > $D/${N}_arm.txt 2>&1
echo "$N: $K entries | $(python3 runs/luckfit.py $D/${N}_base.out --pair $D/${N}_arm.out 2>&1 | tail -1)" > $D/${N}_result.txt
