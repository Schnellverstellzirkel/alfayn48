#!/bin/bash
# queue after the control run sibc1: runner-up exploration at two rates, then damped sibling updates
cd /home/amipo/workspace/Glass-of-water/g2048
until [ -s eval/sibc1_t1790.txt ] && grep -q "32768" eval/sibc1_t1790.txt; do sleep 20; done
sleep 20
runs/ft.sh expl1 0.00015625 1800 300,900,1790 G2048_EXPL=0.01
runs/ft.sh expl2 0.00015625 1800 300,900,1790 G2048_EXPL=0.002
runs/ft.sh sibd1 0.00015625 1800 300,900,1790 G2048_SIB=0.05
