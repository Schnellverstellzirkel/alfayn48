#!/bin/bash
S=$(dirname $0)/..; cd $S
python3 pat1/band.py keep9999v_L0.bin /mnt/steamlibrary/g2048math/techA/loss/ss/band_empty.txt
TOL=0.1 python3 pat1/band.py keep9999v_L0.bin /mnt/steamlibrary/g2048math/techA/loss/ss/band_empty.txt
