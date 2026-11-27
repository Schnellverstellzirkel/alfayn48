#!/bin/bash
# glibc arena test: the live player as a card client, 384 games from split28672, seed 7, default arenas against MALLOC_ARENA_MAX.
# Same bytes expected (allocation does not change a move); measured: wall, peak RSS, median anonymous RSS after 30 s.
cd /home/amipo/workspace/Glass-of-water/g2048; S=$(dirname $0); P=/mnt/steamlibrary/g2048math/pools/own/split28672.bin
run() { local tag=$1; shift; local t0=$(date +%s.%N)
  env "$@" bash runs/player.sh 384 7 $S/$tag.out $P > $S/$tag.player 2>&1 &
  local bp=$! lp="" ; : > $S/$tag.mem
  while kill -0 $bp 2>/dev/null; do [ -z "$lp" ] && lp=$(pgrep -P $(pgrep -P $bp | head -1) 2>/dev/null | head -1; pgrep -f "^$PLAYER_BIN.* $S/$tag.out" | head -1)
    lp=$(pgrep -f -- "--out $S/$tag.out" | head -1)
    [ -n "$lp" ] && awk -v t=$(date +%s.%N) -v t0=$t0 '/^Rss:/{r=$2} /^Anonymous:/{a=$2} END{printf "%.0f %d %d\n", t-t0, r/1024, a/1024}' /proc/$lp/smaps_rollup >> $S/$tag.mem 2>/dev/null
    sleep 2; done; wait $bp
  local w=$(echo "$(date +%s.%N) - $t0" | bc)
  python3 - $S/$tag.mem $tag $w <<'PY'
import sys
r=[l.split() for l in open(sys.argv[1]) if len(l.split())==3]; r=[(float(a),int(b),int(c)) for a,b,c in r]
late=sorted(x[2] for x in r if x[0]>30) or [0]
print(f"{sys.argv[2]}: wall {float(sys.argv[3]):.0f} s, peak rss {max([x[1] for x in r] or [0])} MB, peak anon {max([x[2] for x in r] or [0])} MB, median anon after 30 s {late[len(late)//2]} MB, samples {len(r)}")
PY
}
run A0 X=1
run B4 MALLOC_ARENA_MAX=4
run A1 X=1
run B2 MALLOC_ARENA_MAX=2
for t in B4 A1 B2; do cmp -s $S/A0.out $S/$t.out && echo "$t bytes = A0" || echo "$t BYTES DIFFER from A0"; done
