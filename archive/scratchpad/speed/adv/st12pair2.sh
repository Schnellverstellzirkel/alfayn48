#!/bin/bash
# architecture agent 2026-11-26: st12pair2.sh MODE POOLNAME SEED: the paired test of one part of st12i_c0.99 (G2048_UMALT=5:...:MODE,
# MODE wide or rest) through runs/pairtest.sh, 2,000 games, 4 looks, G2048_U6LOG records of table 5 (the live st12i's masks).
M=/mnt/steamlibrary/g2048math; MD=$1; P=$2; SD=$3; N=st12${MD:0:1}_${P}_$SD; R=$M/u6log/$N; mkdir -p $R
case $P in empty) PA=-;; *) PA=$M/pools/own/$P.bin;; esac
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_CONF PLAYER_BIN G2048_U6LOG G2048_F12 G2048_MSTORE G2048_BLIST G2048_UMALT
bash runs/pairtest.sh runs/player_st12alt.conf 2000 $SD $PA --looks 4 --env G2048_UMALT=5:$M/lean_exits/st12i_c0.99:$MD --env G2048_U6LOG=$R:5 --name $N --ram 6 --gpu 700 --value 72 --kind speed
