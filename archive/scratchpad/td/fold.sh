#!/bin/bash
# fold.sh LAYOUTFILE RAW OUT [LAYOUTOUT]: the raw table written for rails (value plus the points on the board)
cd /home/amipo/workspace/Glass-of-water/g2048
L=$(cat $1); RAYON_NUM_THREADS=1 nice -n 19 target/release/tdlines $3 0 1 $L --load $2 ${4:+--layout $4} 2>&1 | tail -1 | cut -c1-60
