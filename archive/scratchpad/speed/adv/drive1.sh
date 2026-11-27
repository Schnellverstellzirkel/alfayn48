#!/bin/bash
# architecture agent 2026-11-25: build the union advisor, then one card job: the union smoke (hash values) and the plain-store check on solve A's values
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed; A=$S/adv; Q=/home/amipo/workspace/Glass-of-water/g2048/runs/qrun.sh
cd /home/amipo/workspace/Glass-of-water/g2048
$Q speed 1 1 --value 62 --est 180 -- bash $A/build.sh > $A/build5.txt 2>&1; grep -q "^error" $A/build5.txt && { echo "build failed"; grep -A8 "^error" $A/build5.txt | head -30; exit 1; }
cp $S/tgt_adv/release/luck $A/luck_cs3.new && mv $A/luck_cs3.new $A/luck_cs3; cp $S/tgt_adv/release/chainstore $A/chainstore.new && mv $A/chainstore.new $A/chainstore; md5sum $A/luck_cs3 $A/chainstore
$Q speed 1 3 --timed --gpu 1000 --gshared f94:5800 --value 62 --est 2400 -- bash -c "bash $A/smoke_u.sh 1 64 71; echo ==== real; bash $A/real.sh 1000 73"
echo "drive end $(date +%H:%M)"
