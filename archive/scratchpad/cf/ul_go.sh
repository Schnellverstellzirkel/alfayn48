#!/bin/bash
# cf/ul_go.sh: queue the ul0 sequential arm once luck_sh is built from the current src/bin/luck.rs (with --umloose and G2048_UMLOOSE).
cd /home/amipo/workspace/Glass-of-water/g2048
B=/mnt/steamlibrary/g2048math/tgt_net/release/luck
until [ $B -nt src/bin/luck.rs ]; do sleep 30; done
strings $B | grep -q G2048_UMLOOSE && strings $B | grep -q G2048_CFULL || { echo "luck_sh: built without G2048_UMLOOSE"; exit 3; }
cp $B /mnt/steamlibrary/g2048math/bin/luck_sh; echo "luck_sh ready $(md5sum < /mnt/steamlibrary/g2048math/bin/luck_sh | cut -c1-12) $(date +%H:%M)"
mkdir -p /mnt/steamlibrary/g2048math/traces/reread/ul_1
PLAYER_BIN=/mnt/steamlibrary/g2048math/bin/luck_sh PLAYER_FLIGHT=0 runs/qrun.sh net 2 7 --shared f94:6 --value 58 --est 18000 -- python3 runs/seqarm.py --base /mnt/steamlibrary/g2048math/traces/reread/split28672_1/base.out --games 5752 --seed 1 --pool /mnt/steamlibrary/g2048math/pools/own/split28672.bin --out /mnt/steamlibrary/g2048math/traces/reread/ul_1/ul0 --precheck --plain --delta 0.5 --env G2048_UMLOOSE=28672:31744:2:0 -- --follow /mnt/steamlibrary/g2048math/traces/reread/split28672_1/base.tr:/mnt/steamlibrary/g2048math/traces/reread/split28672_1/base.out:27648 --srclog /mnt/steamlibrary/g2048math/traces/reread/ul_1/ul0.{k}.src --trace /mnt/steamlibrary/g2048math/traces/reread/ul_1/ul0.{k}.tr --tracex
echo "ul0 ended $(date +%H:%M)"; tail -3 /mnt/steamlibrary/g2048math/traces/reread/ul_1/ul0.seq
