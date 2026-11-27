#!/bin/bash
M=/mnt/steamlibrary/g2048math; P=$M/u6log/cal/exitpool2.bin; N=$(( $(stat -c %s $P) / 8 ))
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_CONF PLAYER_BIN G2048_U6LOG G2048_F12 G2048_MSTORE G2048_BLIST G2048_UMALT
bash runs/player.sh $N 20261127 $M/u6log/cal/exitpool2.out $P | tail -2
