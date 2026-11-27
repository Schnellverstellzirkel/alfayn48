#!/bin/bash
exec perf stat -x, -o $PSOUT -e task-clock,cycles:u,instructions:u,ls_any_fills_from_sys.dram_io_all,ls_dmnd_fills_from_sys.all -- $BINX "$@"
