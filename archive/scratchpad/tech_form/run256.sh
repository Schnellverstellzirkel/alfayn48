#!/bin/bash
cd /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_form && FORM_LIMIT=450000000 /usr/bin/time -f "peak %M kB wall %e s" ./form3 < in256.txt > out256.txt 2> err256.txt
