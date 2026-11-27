#!/bin/bash
# T3 straddles the 01:11 player.conf change (lazy flags, sq8y in block form, said to keep the bytes): replay the first 100 entries of T3's base
# under the new conf and compare the play columns with T3_base.out
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; D=$S/tech_cls
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_FLIGHT=0 PLAYER_BIN=$S/tech_luck_cls
python3 -c "d=open('$D/T3_pool.bin','rb').read(); open('$D/T3c_pool.bin','wb').write(d[:800])"
runs/player.sh 100 31 $D/T3c_base.out $D/T3c_pool.bin --pstop 3072 > $D/T3c.txt 2>&1
python3 -c "
a=[l.split() for l in open('$D/T3_base.out')][:100]; b=[l.split() for l in open('$D/T3c_base.out')]
print('T3 base under the new conf:', 'same bytes' if a==b else 'same play' if all(x[:4]==y[:4] and x[-1]==y[-1] for x,y in zip(a,b)) else 'PLAY DIFFERS on %d of 100' % sum(x[:4]!=y[:4] for x,y in zip(a,b)))" > $D/T3c_result.txt
