#!/bin/bash
# Mix the voice lines at the timeline's start times over a faint room tone, mux with out/video.mp4, then speed up 1.25x.
cd "$(dirname "$0")"
read -r -a S < <(python3 -c "import json;t=json.load(open('out/timeline.json'));print(' '.join(str(int(s*1000)) for s in t['starts']), int(t['end']*1000))")
NL=$((${#S[@]} - 1)); END=${S[$NL]}
IN=""; FC=""; MIX=""
for ((i=0; i<NL; i++)); do IN="$IN -i voice/v$((i+1)).wav"; FC="$FC[$i:a]adelay=${S[$i]}:all=1[a$i];"; MIX="$MIX[a$i]"; done
FC="${FC}anoisesrc=color=pink:amplitude=0.004:duration=$((END/1000+1)):sample_rate=48000,lowpass=f=900[n];"
FC="${FC}${MIX}[n]amix=inputs=$((NL+1)):normalize=0,alimiter=limit=0.89,atrim=0:$((END/1000)).$(printf %03d $((END%1000)))[out]"
ffmpeg -v error -y $IN -filter_complex "$FC" -map "[out]" -ar 48000 -ac 2 out/mix.wav
ffmpeg -v error -y -i out/video.mp4 -i out/mix.wav -map 0:v -map 1:a -c:v copy -c:a aac -b:a 192k -shortest out/reel_1x.mp4
ffmpeg -v error -y -i out/reel_1x.mp4 -filter_complex "[0:v]setpts=PTS/1.25,fps=60[v];[0:a]atempo=1.25[a]" -map "[v]" -map "[a]" \
  -c:v libx264 -preset medium -crf 17 -pix_fmt yuv420p -c:a aac -b:a 192k out/2048-reel.mp4
ffprobe -v error -show_entries format=duration -of csv=p=0 out/2048-reel.mp4
