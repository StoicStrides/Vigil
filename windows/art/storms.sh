#!/bin/sh
# The storms and the great moth, as large as this screen needs. Each of the twelve storms takes a few minutes on two cores.
set -e; cd "$(dirname "$0")"; mkdir -p out; cp *.py big.c out/; cd out; gcc -O3 -march=native -ffast-math -fopenmp big.c -o bigstorm -lm
RAW=raw FINE=4 python3 laptop.py 3.6 220
RAW=raw python3 ../../../tools/art/wild/bakedark.py laptop ; RAW=raw python3 ../../../tools/art/wild/bakedark.py phone
OLD=../../../app/src/main/assets/moth python3 great.py 3560 moth; cp moth/great_*.webp moth/eye?.webp ../../assets/moth/
