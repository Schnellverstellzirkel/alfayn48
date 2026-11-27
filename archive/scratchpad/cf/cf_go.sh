#!/bin/bash
# cf/cf_go.sh: arm (a) cf0 as a sequential arm (runs/seqarm.py), after ul0 has started. luck_sh has --cfull and --first.
cd /home/amipo/workspace/Glass-of-water/g2048
until [ -s /mnt/steamlibrary/g2048math/traces/reread/ul_1/ul0.seq ]; do sleep 60; done
PLAYER_BIN=/mnt/steamlibrary/g2048math/bin/luck_sh PLAYER_FLIGHT=0 runs/qrun.sh net 2 7 --shared f94:6 --value 57 --est 90000 -- python3 runs/seqarm.py --base /mnt/steamlibrary/g2048math/traces/reread/split28672_1/base.out --games 5752 --seed 1 --pool /mnt/steamlibrary/g2048math/pools/own/split28672.bin --out /mnt/steamlibrary/g2048math/traces/reread/cf_1/cf0s --precheck --plain --delta 0.5 --env G2048_CFULL=30720:1:0 -- --follow /mnt/steamlibrary/g2048math/traces/reread/split28672_1/base.tr:/mnt/steamlibrary/g2048math/traces/reread/split28672_1/base.out:30720 --srclog /mnt/steamlibrary/g2048math/traces/reread/cf_1/cf0s.{k}.src --trace /mnt/steamlibrary/g2048math/traces/reread/cf_1/cf0s.{k}.tr --tracex
echo "cf0s ended $(date +%H:%M)"; tail -3 /mnt/steamlibrary/g2048math/traces/reread/cf_1/cf0s.seq
