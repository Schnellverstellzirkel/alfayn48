#!/bin/bash
# axiom audit, one module at a time, by #print axioms of every theorem named in the source: audit3.sh MOD...
cd /mnt/steamlibrary/g2048math
for m in "$@"; do
  { echo "import $m"; grep -oE '^(protected )?theorem [A-Za-z0-9_.'"'"']+' $m.lean | awk '{print $NF}' | sort -u | sed 's/^/#print axioms /'; } > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/aud/B_$m.lean
  out=$(LEAN_PATH=. /mnt/steamlibrary/elan/toolchains/leanprover--lean4---v4.35.0/bin/lean /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/aud/B_$m.lean 2>&1)
  n=$(echo "$out" | grep -c "depends on axioms\|does not depend on any axioms")
  bad=$(echo "$out" | grep "depends on axioms" | grep -vE "axioms: \[(propext|Classical.choice|Quot.sound)(, (propext|Classical.choice|Quot.sound))*\]" | head -3)
  err=$(echo "$out" | grep -c "error")
  echo "$m theorems=$(grep -cE '^(protected )?theorem ' $m.lean) printed=$n errors=$err nonstandard: $bad"
done
