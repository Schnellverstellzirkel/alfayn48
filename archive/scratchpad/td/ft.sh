#!/bin/bash
# ft.sh TAG TARGET SEED BETA [--fixed]: the five-shape table after round 2 of the 1-ply learning, continued with learning games played two tiles ahead
# (restarts from the rule player's boards), 6 rounds of 1,000 games, the trainer's reading at two tiles ahead on 400 games after each
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
target/release/tdlines $S/td/ft_$1.bin 6000 $3 --shapes lines,squares,L,T,S --stages 11,12,13 --load $S/td/all5_s4_r2_raw.bin --play 2 --target $2 --beta $4 $5 --restart 0.5 --pool $S/td/pool_rule.bin --rounds 6 --report 1000 --eval 400 --ahead 2 --evalsums
