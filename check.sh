#!/usr/bin/env bash
# All that has to hold before a pull request goes in. The CI runs the same on two computers, and its job `test` says how it ended.
#
#     ./check.sh            format, clippy, tests, the judges of the signs, the traps, the examples of the issues, the limits, the sheets, the room at a point, the dimensions of CAD programs, letters with a weak stroke, the fonts of CAD drawings and the rule of a text aslant, and the count of the values
#     ./check.sh --write    the same, and the lists of what is read today are made new: look at their diff
#     ./check.sh --only NAME...
#                           some of its steps, with the rule of a text aslant for their pages: lint, page, tests, signs, sheets, limits, gaps, cad, weak, cadfonts
#     ./check.sh --daily [--write] [NAME...]
#                           what is slow: damaged, chance, sizes, large-1 to large-4, taught; --write makes their lists new (all four large parts together for known-large.txt)
#
# At the end it says where the time went (examples/check/times.rs). The logs are in target/check, and the badges and the table that are
# drawn from them in target/board (docs/score.md). It needs Rust and Python 3 without packages.
set -u
cd "$(dirname "$0")" || exit 1
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-6}" PYTHONDONTWRITEBYTECODE=1
logs=target/check

judge() { python3 -I "tests/judge/$1.py" "${@:2}"; }

# step NAME COMMAND...: runs it with its log, and says how long it took. NAME.time has when it began, its seconds on the clock and those
# of the processors for it and all that it started (own, system). With --only it does nothing for a step that is not in $steps.
step() {
  [ -z "$steps" ] || case " $steps " in *" $1 "*) ;; *) return ;; esac
  local name=$1 start=$SECONDS TIMEFORMAT="$SECONDS %R %U %S"
  shift
  local -x CHECK_STEP=$name
  if { time "$@" >"$logs/$name.log" 2>&1; } 2>"$logs/$name.time"; then
    echo "ok      $name, $((SECONDS - start)) s"
  else
    touch "$logs/$name.failed"
    echo "FAILED  $name, $((SECONDS - start)) s: $logs/$name.log"
  fi
}

# Waits for the steps before, and ends with the logs of those that failed.
all_well() {
  wait
  local failed=0 file
  for file in "$logs"/*.failed; do
    [ -e "$file" ] || continue
    failed=1
    echo
    echo "== $(basename "$file" .failed)"
    grep -v '^ *\(Compiling\|Checking\|Running\|Finished\)\|^test .* ok$\|^$' "${file%.failed}.log" | tail -n 60
  done
  [ "$failed" = 0 ] || { times_of_all; exit 1; }
}

# Where the time went. Without the program for it (the build is red) there is nothing to say.
times_of_all() {
  echo
  [ ! -x target/release/examples/check ] || target/release/examples/check times "$logs"
}

lint() {
  cargo fmt --check &&
    cargo clippy --locked --release --all-targets --all-features -- -D warnings &&
    cargo clippy --locked --release --lib -- -D warnings
}
build() { cargo build --locked --release --all-features --examples --tests; }
page() { cargo build --locked --release --lib --target wasm32-unknown-unknown; }
fonts() { python3 -I tests/signs/fonts.py --check; }
gaps() { judge gaps $write && judge before $write && judge before --rows $write; }
weak() { judge weak $write; }
cadfonts() { judge test_cadfonts && judge cadfonts $write; }
packs_of_signs() { fonts && judge doors pack; }
tests() { target/release/examples/check tests "$logs"; }
signs() { judge run doors $write && judge alike $write && judge turned traps $write && judge beside $write && judge sure $write; }
sheets() { judge test_score && judge test_parts && judge run sheets --known tests/judge/known.txt $write; }

damaged() {
  judge damage --seed 1 && judge run sheets --damaged 1 --known tests/judge/known.txt $write &&
    judge aslant target/letters/sheets/damaged-1/*.pack
}
large() {
  judge doors pack --large --part "$1" --out "target/letters/doors-large/part-$1" && judge run doors --large --part "$1" &&
    judge aslant "target/letters/doors-large/part-$1"/*.pack
}
cad() { python3 -I tests/cad/test_cut.py && judge test_cad && judge cad $write; }
chance() { judge turned chance --seed 1 $write && judge aslant target/letters/turned/chance.pack; }
sizes() { judge sizes --seed 1 $write && judge aslant target/letters/turned/sizes-1.pack && judge aslant --chance; }
# The numbers of the front page, out of the logs of this run. Red when a judge says its counts in a way that is not understood, and when a
# step that counts something has no row there, or a row no step.
board() {
  local all ran
  all=$(judge parts counted "$1") && ran=$(judge parts counted "$@") &&
    BOARD_DAY=$(date -u +%F) BOARD_ALL=$all BOARD_RAN=$ran target/release/examples/board "$1" target/board "$logs"
}
# After the others, as it reads the pages that they made.
aslant() { judge aslant --since "$logs/began" ${steps:+--of $steps}; }
# The same numbers come out again, byte for byte, on Linux x86-64 (docs/letters.md).
taught() {
  python3 -I tests/judge/shapes.py --taught &&
    mkdir -p target/taught &&
    target/release/examples/teach target/letters/shapes.pack target/taught --seed 1 --steps 40000 &&
    cmp target/taught/letters.bin src/letters.bin &&
    cmp target/taught/examples.bin src/examples.bin
}
part() {
  case "$1" in
    large-*) large "${1#large-}" ;;
    *) "$1" ;;
  esac
}

write=
want_daily=
want_only=
steps=
chosen=
while [ "$#" -gt 0 ]; do
  case "$1" in
    --write) write=--write ;;
    --daily) want_daily=1 ;;
    --only) want_only=1 ;;
    ""|-*)
      sed -n '4,9p' "$0"
      exit 2
      ;;
    *) chosen="${chosen:+$chosen }$1" ;;
  esac
  shift
done

daily=
large_mode=none
if [ -n "$want_only" ]; then
  [ -z "$want_daily$write" ] || { echo "--only goes with nothing but the names of steps"; exit 2; }
  steps=$(judge parts only $chosen) || { echo "$steps"; exit 2; }
elif [ -n "$want_daily" ]; then
  parts=$(judge parts names) || exit 1
  if [ -z "$chosen" ]; then
    daily=$parts
  else
    seen=" "
    for name in $chosen; do
      case " $parts " in *" $name "*) ;; *) echo "the parts are: $parts" && exit 2 ;; esac
      case "$seen" in *" $name "*) continue ;; esac
      seen="$seen$name "
      daily="${daily:+$daily }$name"
    done
    [ -n "$daily" ] || { echo "the parts are: $parts"; exit 2; }
  fi
  large_mode=$(judge parts large $daily) || exit 1
  if [ "$large_mode" = some ] && [ -n "$write" ]; then
    echo "--write needs all parts of the large set together to write known-large.txt"
    exit 2
  fi
elif [ -n "$chosen" ]; then
  sed -n '4,9p' "$0"
  exit 2
fi

mkdir -p "$logs"
rm -f "$logs"/*.log "$logs"/*.failed "$logs"/*.time "$logs"/asked.tsv "$logs"/tests.tsv "$logs"/large-*.json
# What `ask` said in a run before is of another program, or of other pages.
rm -rf "$logs/asked"
# A pack that is older than this file is of a run before, or of the long check: the short one does not count it (aslant.py).
: >"$logs/began"
export CHECK_TIMES="$PWD/$logs"
rm -rf target/board

step packs-of-signs packs_of_signs &
case " $daily " in "  " | *" damaged "*) step packs-of-sheets judge sheets pack & ;; esac
if [ -z "$daily" ]; then
  step lint lint &
fi
step build build
all_well

if [ -n "$daily" ]; then
  for name in $daily; do
    [ "$name" = taught ] || step "$name" part "$name" &
  done
  wait
  [ "$large_mode" != all ] || step signs-large judge parts sum "$logs" $write
  case " $daily " in *" taught "*) step taught taught ;; esac
  all_well
  step board board daily $daily
  all_well
  for name in $daily; do tail -n 2 "$logs/$name.log"; done
  [ "$large_mode" != all ] || grep -h '^WRONG without' "$logs/signs-large.log"
  [ "$large_mode" != some ] || echo "only some parts of the large set ran; known-large.txt was not compared"
  times_of_all
  echo "All is well, $SECONDS s"
  exit
fi

if [ -n "$write" ]; then
  VALUES_WRITE=1 HAND_WRITE=1 step written cargo test --locked --release --test values --test hand --all-features
fi
step tests tests &
step signs signs &
step sheets sheets &
step limits judge limits $write &
step gaps gaps &
step cad cad &
step weak weak &
step cadfonts cadfonts &
step page page &
all_well
step aslant aslant
all_well
step board board check $chosen
all_well
echo
grep -hs '^doors:\|^alike:\|^traps:\|^beside:\|^sure:\|^limits:\|^sheets:\|^gaps:\|^before:\|^rows:\|^cad:\|^cadfonts: .* in \|^WRONG WITHOUT\|^aslant:\|^weak: [0-9]* pages' "$logs/signs.log" "$logs/cad.log" "$logs/limits.log" "$logs/sheets.log" "$logs/gaps.log" "$logs/weak.log" "$logs/cadfonts.log" "$logs/aslant.log"
grep -hs '^[0-9]* values: \|^[0-9]* values turned: \|^[0-9]* are right level and not turned\|^tests: ' "$logs/tests.log"
grep -hs '^board: ' "$logs/board.log"
times_of_all
echo "All is well, $SECONDS s"
