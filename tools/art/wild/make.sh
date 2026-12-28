#!/bin/sh
# Makes everything for the moths, the koi and the storms, at the size that the app uses. It takes about half an hour.
set -e; cd "$(dirname "$0")"; mkdir -p out; A=../../../app/src/main/assets
BIG=640 python3 moths.py
BIG=1600 NAME=great python3 moths.py emperor
LONG=1440 python3 koi.py
mkdir -p $A/moth $A/pond $A/storm; cp out/*_wing.webp out/*_body.webp $A/moth/; cp out/koi_* out/mark_* out/pad* out/lily.webp $A/pond/
# moth/eyef.webp and moth/eyeh.webp are the two eyes of the great moth, made larger still by setting BIG and CROP.
gcc -O3 -march=native -ffast-math -fopenmp storm.c -o storm -lm
python3 storm.py 1.8 124; python3 sea.py 1.8 124; python3 bake.py
