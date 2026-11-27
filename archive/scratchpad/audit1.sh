#!/bin/bash
# axiom audit, one module at a time: audit1.sh MOD...
cd /mnt/steamlibrary/g2048math
for m in "$@"; do { echo "import $m"; echo "import Lean"; cat /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/aud/body.txt; } > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/aud/A_$m.lean
LEAN_PATH=. /mnt/steamlibrary/elan/toolchains/leanprover--lean4---v4.35.0/bin/lean /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/aud/A_$m.lean 2>&1 | grep -E "^$m |error" | head -3; done
