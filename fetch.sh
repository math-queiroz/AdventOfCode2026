#!/usr/bin/env bash
# Usage: ./fetch.sh [day]   (defaults to today)
set -euo pipefail
cd "$(dirname "$0")"

day=$((10#${1:-$(date +%d)}))
dd=$(printf %02d "$day")
url="https://adventofcode.com/2026/day/$day"

if [ ! -s .session ]; then
  read -rsp "AoC session cookie: " s && echo
  (umask 077 && echo "$s" > .session)
fi
get() { curl -fsS -H "Cookie: session=$(cat .session)" "$@"; }

get "$url/input" -o "input/$dd.txt"
get "$url" | perl -0777 -ne 'print "$1\n" while /<article[^>]*>(.*?)<\/article>/gs' > "input/prompt/$dd.md"
echo "Saved input/$dd.txt and input/prompt/$dd.md"
