#!/usr/bin/env bash
# Scaffold an Advent of Code day and optionally download its input.
#
# Usage: scripts/scaffold.sh <year> <day> [-d|--download]

set -euo pipefail

usage() {
    echo "Usage: $0 <year> <day> [-d|--download]" >&2
    exit 1
}

download=false
args=()
for arg in "$@"; do
    case "$arg" in
        -d | --download) download=true ;;
        -h | --help) usage ;;
        *) args+=("$arg") ;;
    esac
done

[[ ${#args[@]} -eq 2 ]] || usage
year=${args[0]}
day=$((10#${args[1]}))
[[ $year =~ ^[0-9]{4}$ ]] || { echo "invalid year: $year" >&2; exit 1; }
((day >= 1 && day <= 25)) || { echo "invalid day: $day" >&2; exit 1; }

root=$(cd "$(dirname "$0")/.." && pwd)
crate="$root/aoc$year"
dd=$(printf "%02d" "$day")

# Create the year's crate if needed (cargo adds it to the workspace members).
if [[ ! -d $crate ]]; then
    (cd "$root" && cargo new --quiet --vcs none "aoc$year")
    rm -f "$crate/src/main.rs"
    (cd "$crate" && cargo add --quiet aoc-rust itertools)
fi

# Paths expected by aoc-rust: data/{inputs,examples}/dayNN.txt
bin="$crate/src/bin/day$dd.rs"
input="$crate/data/inputs/day$dd.txt"
example="$crate/data/examples/day$dd.txt"
mkdir -p "$(dirname "$bin")" "$(dirname "$input")" "$(dirname "$example")"

if [[ -e $bin ]]; then
    echo "skip: $bin already exists"
else
    cat >"$bin" <<EOF
use std::fmt::Display;

aoc_rust::solution!($year, $day);

fn part_one(_input: &str) -> Option<impl Display> {
    None::<u32>
}

fn part_two(_input: &str) -> Option<impl Display> {
    None::<u32>
}
EOF
    echo "created: $bin"
fi

[[ -e $example ]] || { touch "$example" && echo "created: $example"; }

if $download; then
    if [[ -s $input ]]; then
        echo "skip: $input already exists"
    else
        aoc download --year "$year" --day "$day" --input-only --input-file "$input" --overwrite
        echo "downloaded: $input"
    fi
fi

echo "run: cargo run -p aoc$year --bin day$dd"
