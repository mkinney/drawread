#!/usr/bin/env bash
# What the job `draw` of .github/workflows/board.yml does: takes the data that the branch `board` has, puts in the counts of this run
# and draws all of it again. It writes nothing but the folder OUT, and leaves it empty when the numbers on the board are newer.
#
#     GITHUB_SHA=COMMIT BOARD_RED=0 bash examples/board/draw.sh check|daily LOGS OUT
#
# LOGS has the logs, or folders with them. OUT/drawn-on names the commit of the board that this stands on.
# Provenance: original code; that an old run never takes the place of newer numbers is from mkinney/drawing-to-part (ci.yml, Apache-2.0, ours).
set -euo pipefail
run=$1 logs=$2 out=$3
rm -rf "$out"
mkdir -p "$out"

there=$(git ls-remote --heads origin refs/heads/board)
on=nothing
if [ -n "$there" ]; then
  git fetch -q origin refs/heads/board
  on=$(git rev-parse FETCH_HEAD)
  # A board without data, or with data of another form, begins anew.
  if git cat-file -e "$on:board.tsv" 2>/dev/null; then
    git show "$on:board.tsv" >"$out/board.tsv"
    had=$(awk -F '\t' -v row="last-$run" '$1 == row { print $3 }' "$out/board.tsv")
    # An old run that is started again never takes the place of newer numbers of the same sets.
    if [ -n "$had" ] && [ "$had" != "$GITHUB_SHA" ] && git merge-base --is-ancestor "$GITHUB_SHA" "$had" 2>/dev/null; then
      echo "the board has the numbers of $had, which is newer: nothing to do"
      rm -rf "$out"
      exit 0
    fi
  fi
fi

BOARD_DAY=$(date -u +%F)
# A green run has counted all of them. What a red one has not counted keeps its older numbers, with their day and commit.
BOARD_ALL=$(python3 -I tests/judge/parts.py counted "$run")
export BOARD_DAY BOARD_ALL BOARD_RAN=$BOARD_ALL
folders=("$logs")
for folder in "$logs"/*/; do [ ! -d "$folder" ] || folders+=("$folder"); done
cargo run --quiet --locked --release --example board -- "$run" "$out" "${folders[@]}"
echo "$on" >"$out/drawn-on"
