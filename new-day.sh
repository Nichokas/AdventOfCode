#!/usr/bin/env bash
set -euo pipefail

if [[ ! "${1:-}" =~ ^[1-9][0-9]*$ ]]; then
    echo "Usage: ./new-day.sh <day>" >&2
    exit 1
fi

cd "$(dirname "$0")"
cargo init "$1" --name "day$1" --vcs none
cp template.rs "$1/src/main.rs"
touch "$1/input.txt"
