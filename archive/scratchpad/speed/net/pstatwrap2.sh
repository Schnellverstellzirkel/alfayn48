#!/bin/bash
exec perf stat -x, -o $PSOUT -e task-clock,cycles:u,instructions:u,ls_any_fills_from_sys.dram_io_all,ls_dmnd_fills_from_sys.local_l2,ls_dmnd_fills_from_sys.local_ccx,ls_dmnd_fills_from_sys.dram_io_near,ls_l1_d_tlb_miss.all,ls_l1_d_tlb_miss.all_l2_miss -- $BINX "$@"
