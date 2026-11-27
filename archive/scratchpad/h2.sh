#!/bin/bash
# h2.sh: second headline seed from an empty board, the player of today against the configuration of 2026-11-16 14:05, paired.
cd /home/amipo/workspace/Glass-of-water/g2048
bash runs/player.sh 4096 20261114 eval/luck_player_20261117_s14.txt | tail -1
PLAYER_CONF=runs/player_1116.conf bash runs/player.sh 4096 20261114 eval/luck_player1116_s14.txt | tail -1
