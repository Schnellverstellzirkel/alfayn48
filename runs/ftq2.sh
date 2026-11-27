#!/bin/bash
# after ftq1.sh: sibling updates with the capped target
cd /home/amipo/workspace/Glass-of-water/g2048
until grep -q "sibd1 t1790" eval/ft.log 2>/dev/null; do sleep 20; done
runs/ft.sh sibk1 0.00015625 1800 300,900,1790 G2048_SIB=1 G2048_SIBCLAMP=1
