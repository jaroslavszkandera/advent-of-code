#!/usr/bin/env bash
set -euo pipefail

YY=26
DD=$(printf '%02d' "$1")
mkdir -p inputs
curl --cookie "$(cat ~/.config/aoc-session)" \
  "https://adventofcode.com/20$YY/day/$((10#$DD))/input" \
  -o inputs/"$YY"_"$DD".txt
