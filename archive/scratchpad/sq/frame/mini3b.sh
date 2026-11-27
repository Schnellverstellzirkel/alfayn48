#!/bin/bash
# 3 rows x 4: rigid frames that may translate as a block (shape kept, so the cascade path stays), W 0
B=/mnt/steamlibrary/g2048math/tgt_lean/release/mini
echo "== G 6 row translating, 3 placements"; $B 3 6 0 8:9,9:8,10:7,11:6 0:9,1:8,2:7,3:6 4:9,5:8,6:7,7:6 2>&1 | grep -E "states|placement 8:9,9:8,10:7,11:6 "
echo "== G 6 DE/CB strict"; $B 3 6 0 0:8,1:9,4:7,5:6 2>&1 | grep -E "states|placement 0:8,1:9,4:7,5:6 "
echo "== G 6 DE/CB translating, 6 placements"; $B 3 6 0 0:8,1:9,4:7,5:6 1:8,2:9,5:7,6:6 2:8,3:9,6:7,7:6 4:8,5:9,8:7,9:6 5:8,6:9,9:7,10:6 6:8,7:9,10:7,11:6 2>&1 | grep -E "states|placement 0:8,1:9,4:7,5:6 "
echo "== G 6 ED/CB strict"; $B 3 6 0 0:9,1:8,4:7,5:6 2>&1 | grep -E "states|placement 0:9,1:8,4:7,5:6 "
echo "== G 6 ED/CB translating, 6 placements"; $B 3 6 0 0:9,1:8,4:7,5:6 1:9,2:8,5:7,6:6 2:9,3:8,6:7,7:6 4:9,5:8,8:7,9:6 5:9,6:8,9:7,10:6 6:9,7:8,10:7,11:6 2>&1 | grep -E "states|placement 0:9,1:8,4:7,5:6 "
echo "== G 7 row translating, 3 placements"; $B 3 7 0 8:10,9:9,10:8,11:7 0:10,1:9,2:8,3:7 4:10,5:9,6:8,7:7 2>&1 | grep -E "states|placement 8:10,9:9,10:8,11:7 "
echo "== G 7 DE/CB strict"; $B 3 7 0 0:9,1:10,4:8,5:7 2>&1 | grep -E "states|placement 0:9,1:10,4:8,5:7 "
echo "== G 7 DE/CB translating, 6 placements"; $B 3 7 0 0:9,1:10,4:8,5:7 1:9,2:10,5:8,6:7 2:9,3:10,6:8,7:7 4:9,5:10,8:8,9:7 5:9,6:10,9:8,10:7 6:9,7:10,10:8,11:7 2>&1 | grep -E "states|placement 0:9,1:10,4:8,5:7 "
echo "== G 7 ED/CB strict"; $B 3 7 0 0:10,1:9,4:8,5:7 2>&1 | grep -E "states|placement 0:10,1:9,4:8,5:7 "
echo "== G 7 ED/CB translating, 6 placements"; $B 3 7 0 0:10,1:9,4:8,5:7 1:10,2:9,5:8,6:7 2:10,3:9,6:8,7:7 4:10,5:9,8:8,9:7 5:10,6:9,9:8,10:7 6:10,7:9,10:8,11:7 2>&1 | grep -E "states|placement 0:10,1:9,4:8,5:7 "
echo "== G 8 row translating, 3 placements"; $B 3 8 0 8:11,9:10,10:9,11:8 0:11,1:10,2:9,3:8 4:11,5:10,6:9,7:8 2>&1 | grep -E "states|placement 8:11,9:10,10:9,11:8 "
echo "== G 8 DE/CB strict"; $B 3 8 0 0:10,1:11,4:9,5:8 2>&1 | grep -E "states|placement 0:10,1:11,4:9,5:8 "
echo "== G 8 DE/CB translating, 6 placements"; $B 3 8 0 0:10,1:11,4:9,5:8 1:10,2:11,5:9,6:8 2:10,3:11,6:9,7:8 4:10,5:11,8:9,9:8 5:10,6:11,9:9,10:8 6:10,7:11,10:9,11:8 2>&1 | grep -E "states|placement 0:10,1:11,4:9,5:8 "
echo "== G 8 ED/CB strict"; $B 3 8 0 0:11,1:10,4:9,5:8 2>&1 | grep -E "states|placement 0:11,1:10,4:9,5:8 "
echo "== G 8 ED/CB translating, 6 placements"; $B 3 8 0 0:11,1:10,4:9,5:8 1:11,2:10,5:9,6:8 2:11,3:10,6:9,7:8 4:11,5:10,8:9,9:8 5:11,6:10,9:9,10:8 6:11,7:10,10:9,11:8 2>&1 | grep -E "states|placement 0:11,1:10,4:9,5:8 "
