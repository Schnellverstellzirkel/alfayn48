#!/bin/bash
cd /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_form && CAP0=300 CHAIN_LIMIT=130000000 /usr/bin/time -f "peak %M kB wall %e s" ./chain3 < inpos_s.txt > outpos.txt 2> errpos.txt
