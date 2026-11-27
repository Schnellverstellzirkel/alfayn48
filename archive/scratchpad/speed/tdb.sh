#!/bin/bash
export RAYON_NUM_THREADS=1; T=$(mktemp -d -p /tmp/claude-1000)
for V in "--shapes lines,squares,L,T,S --stages 11,12,13" "--squares"; do
  for B in td_ref2 td_new3; do s=$(date +%s.%N); /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/$B $T/$B.out 1500 5 $V --eval 8 --ahead 2 > $T/$B.log 2>&1; e=$(date +%s.%N); echo "$B $V: $(grep -a -o -- '--eval.*' $T/$B.log | cut -c1-150) | whole run $(echo "$e - $s" | bc | cut -c1-5) s"; done
  cmp -s $T/td_ref2.out $T/td_new3.out && echo "  same OUT bytes" || echo "  OUT DIFFERS"
  [ "$(grep -a -o -- '--eval.*moves [0-9]*' $T/td_ref2.log)" = "$(grep -a -o -- '--eval.*moves [0-9]*' $T/td_new3.log)" ] && echo "  same --eval line" || echo "  --eval line DIFFERS"
done; rm -rf $T
