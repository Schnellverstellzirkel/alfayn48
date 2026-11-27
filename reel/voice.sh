#!/bin/bash
# voice.sh N URL: download take N to voice/lN.mp3 and apply the voice chain to voice/vN.wav
cd "$(dirname "$0")"
AF='silenceremove=start_periods=1:start_threshold=-45dB,areverse,silenceremove=start_periods=1:start_threshold=-45dB,areverse,highpass=f=90,equalizer=f=4500:t=q:w=1.2:g=-4,equalizer=f=8000:t=q:w=1.0:g=-5,highshelf=f=10000:g=-4,deesser=i=0.6:m=0.5:f=0.5,acompressor=threshold=-24dB:ratio=4:attack=4:release=90:knee=4:makeup=3,alimiter=limit=0.7:level=false,loudnorm=I=-16:TP=-2:LRA=5'
curl -s -o voice/l$1.mp3 "$2" && ffmpeg -y -loglevel error -i voice/l$1.mp3 -af "$AF" -ar 48000 -ac 1 voice/v$1.wav && echo "v$1 $(ffprobe -v error -show_entries format=duration -of csv=p=0 voice/v$1.wav)"
