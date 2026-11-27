#!/bin/bash
# architecture agent 2026-11-26: st12pair.sh POOLNAME SEED RAM: the paired test of the st12i_c0.99 arm (runs/player_st12c99.conf)
# through runs/pairtest.sh, 2,000 games, 4 looks, with G2048_U6LOG records of table 5 for the moves changed a game.
M=/mnt/steamlibrary/g2048math; P=$1; SD=$2; N=st12c99_${P}_$SD; R=$M/u6log/$N; mkdir -p $R
case $P in empty) PA=-;; *) PA=$M/pools/own/$P.bin;; esac
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_CONF PLAYER_BIN G2048_U6LOG G2048_F12 G2048_MSTORE G2048_BLIST
bash runs/pairtest.sh runs/player_st12c99.conf 2000 $SD $PA --looks 4 --env G2048_U6LOG=$R:5 --name $N --ram ${3:-7} --gpu 700 --value 72 --kind speed
