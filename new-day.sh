#!/usr/bin/env bash
set -euo pipefail

if [[ ! "${1:-}" =~ ^20[0-9]{2}$ || ! "${2:-}" =~ ^[1-9][0-9]*$ ]]; then
    echo "Usage: ./new-day.sh <year> <day>" >&2
    exit 1
fi

cd "$(dirname "$0")"
day="$1/$2"
# Cargo requires package names to be unique across the whole workspace.
cargo init "$day" --name "aoc$1-day$2" --vcs none
cp template.rs "$day/src/main.rs"
touch "$day/input.txt"
