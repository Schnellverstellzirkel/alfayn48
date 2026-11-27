#!/bin/bash
# lab5chain.sh (architecture agent, 2026-11-24): the G=5 lab steps through the planner, one after the other, each at its own size
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed; CS=$S/cs; Q="/home/amipo/workspace/Glass-of-water/g2048/runs/qrun.sh"; cd /home/amipo/workspace/Glass-of-water/g2048
$Q speed 2 1 --short --est 60 -- bash $CS/lab5step.sh check || exit 1
grep -q "player 0.998743659" $CS/lab5chain.txt || { echo "windowed play differs at G=4: stop"; exit 1; }
$Q speed 1 1 --low --value 57 --est 300 -- bash $CS/lab5step.sh self || exit 1
$Q speed 1 3 --low --value 57 --est 1200 -- bash $CS/lab5step.sh out 0.9999 || exit 1
$Q speed 1 1.5 --low --value 57 --est 2400 -- bash $CS/lab5step.sh play 0.9999 "f32 u12 u16 u14 q12x"
$Q speed 1 3 --low --value 57 --est 1200 -- bash $CS/lab5step.sh out 0.99 || exit 1
$Q speed 1 1.5 --low --value 57 --est 1500 -- bash $CS/lab5step.sh play 0.99 "f32 u12 u16"
rm -f $CS/g4w.bin; echo "chain end $(date +%H:%M)"
