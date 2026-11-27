#!/bin/bash
# runs/tbargs.sh GLOB...: the `--tb SPEC:POLICY` arguments of luck for the solved frames whose policy file matches one of
# the globs (relative to /mnt/steamlibrary/g2048math/tb, without the .pol.done), in the order given. A policy
# TAG_<spec name>.pol belongs to runs/tbspec/<spec name>.txt (tags hold no underscore). The first frame that holds a
# board plays it, so the order matters.
M=/mnt/steamlibrary/g2048math/tb; cd /home/amipo/workspace/Glass-of-water/g2048 || exit 1
for g in "$@"; do for d in $M/$g.pol.done; do [ -f "$d" ] || continue; p=${d%.done}; n=$(basename "$p" .pol); s=runs/tbspec/${n#*_}.txt; [ -f "$s" ] && printf -- "--tb %s:%s " "$s" "$p"; done; done
