#!/bin/bash
exec perf record -e ls_l1_d_tlb_miss.all_l2_miss:u -c 20011 -e ls_any_fills_from_sys.dram_io_all:u -c 20011 -o $PROUT -- $BINX "$@"
