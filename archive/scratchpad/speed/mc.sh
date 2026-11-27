#!/bin/bash
# mc.sh LABEL GAMES "ARGS" BINARY...: cycles and where the data reads are served (L1 miss, L2 hit, L2 miss, data TLB)
L=$1; N=$2; A=$3; shift 3
for B in "$@"; do perf stat -e instructions,cycles,L1-dcache-load-misses,l2_cache_req_stat.dc_hit_in_l2,l2_cache_req_stat.ls_rd_blk_c,dTLB-load-misses,ls_l1_d_tlb_miss.all -x, -o /tmp/claude-1000/mc.perf $B $N 9 $A > /tmp/claude-1000/mc.out 2>&1; printf "%-12s %s: " $(basename $B) "$L"; awk -F, '$3!=""{printf "%s %.3e | ", $3, $1}' /tmp/claude-1000/mc.perf; echo; done
