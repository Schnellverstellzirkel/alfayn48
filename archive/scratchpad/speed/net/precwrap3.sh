#!/bin/bash
exec perf record -e ls_any_fills_from_sys.dram_io_all:u -c 10007 -o $PROUT -- $BINX "$@"
