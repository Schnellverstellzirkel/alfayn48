#!/bin/bash
# architecture agent 2026-11-26: the live player from N exit afterstates of uni6x (cal1.py pool, one new tile each), one game a board.
M=/mnt/steamlibrary/g2048math; P=$M/u6log/cal/exitpool.bin; N=$(( $(stat -c %s $P) / 8 ))
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_CONF PLAYER_BIN G2048_U6LOG G2048_F12 G2048_MSTORE G2048_BLIST G2048_UMALT
bash runs/player.sh $N 20261126 $M/u6log/cal/exitpool.out $P | tail -2
